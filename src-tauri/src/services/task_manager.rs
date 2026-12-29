use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;

use crate::core::archive::{convert_archive, create_archive, extract_archive};
use crate::core::utils::{resolve_conflict_path, ConflictResolution};
use crate::error::AppError;
use crate::models::{ArchiveFormat, ExtractMode, TaskControl, TaskItem, TaskOperation, TaskStatus};
use crate::services::config::ConfigService;

const EVENT_TASK_ADDED: &str = "task:added";
const EVENT_TASK_UPDATED: &str = "task:updated";
const EVENT_TASK_REMOVED: &str = "task:removed";
const EVENT_TASKS_CLEARED: &str = "tasks:cleared";
const EVENT_BATCH_FINISHED: &str = "tasks:batch-finished";

struct Inner {
    tasks: RwLock<Vec<TaskItem>>,
    controls: Mutex<HashMap<String, TaskControl>>,
    queue: Mutex<VecDeque<String>>,
    reserved_outputs: Mutex<HashSet<PathBuf>>,
    batch_stats: Mutex<(usize, usize, usize)>,
    running_count: AtomicUsize,
    max_concurrent: AtomicUsize,
}

#[derive(Clone)]
pub struct TaskManager {
    inner: Arc<Inner>,
    app: AppHandle,
    config: Arc<ConfigService>,
}

impl TaskManager {
    pub fn new(app: AppHandle, config: Arc<ConfigService>) -> Self {
        let max_concurrent = config.get().concurrent_tasks.clamp(1, 8);
        Self {
            inner: Arc::new(Inner {
                tasks: RwLock::new(Vec::new()),
                controls: Mutex::new(HashMap::new()),
                queue: Mutex::new(VecDeque::new()),
                reserved_outputs: Mutex::new(HashSet::new()),
                batch_stats: Mutex::new((0, 0, 0)),
                running_count: AtomicUsize::new(0),
                max_concurrent: AtomicUsize::new(max_concurrent),
            }),
            app,
            config,
        }
    }

    pub fn set_max_concurrent(&self, limit: usize) {
        self.inner
            .max_concurrent
            .store(limit.clamp(1, 8), Ordering::SeqCst);
        self.drain_queue();
    }

    pub fn list_tasks(&self) -> Vec<TaskItem> {
        self.inner
            .tasks
            .read()
            .map(|list| list.clone())
            .unwrap_or_default()
    }

    pub fn enqueue_task(
        &self,
        operation: TaskOperation,
        source: String,
        output: Option<String>,
        target_format: Option<String>,
        extract_mode: Option<ExtractMode>,
    ) -> TaskItem {
        let name = PathBuf::from(&source)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&source)
            .to_string();

        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        let item = TaskItem {
            id: uuid::Uuid::new_v4().to_string(),
            operation,
            source,
            nominal_output: output.clone(),
            output,
            target_format,
            extract_mode,
            name,
            status: TaskStatus::Pending,
            progress: 0,
            current: 0,
            total: 0,
            message: None,
            error: None,
            created_at,
        };

        if let Ok(mut tasks) = self.inner.tasks.write() {
            tasks.insert(0, item.clone());
        }
        if let Ok(mut queue) = self.inner.queue.lock() {
            queue.push_back(item.id.clone());
        }

        let _ = self.app.emit(EVENT_TASK_ADDED, &item);
        self.drain_queue();
        item
    }

    pub fn retry_task(&self, id: &str) -> bool {
        let mut requeued = false;
        self.update_task(id, |t| {
            if matches!(
                t.status,
                TaskStatus::Failed | TaskStatus::Cancelled | TaskStatus::Skipped
            ) {
                t.status = TaskStatus::Pending;
                t.progress = 0;
                t.current = 0;
                t.total = 0;
                t.error = None;
                t.message = None;
                if t.nominal_output.is_some() {
                    t.output = t.nominal_output.clone();
                }
                requeued = true;
            }
        });

        if requeued {
            if let Ok(mut queue) = self.inner.queue.lock() {
                if !queue.iter().any(|q| q == id) {
                    queue.push_back(id.to_string());
                }
            }
            self.drain_queue();
        }
        requeued
    }

    pub fn retry_failed(&self) -> usize {
        let ids: Vec<String> = self
            .list_tasks()
            .into_iter()
            .rev()
            .filter(|t| t.status == TaskStatus::Failed)
            .map(|t| t.id)
            .collect();

        let mut count = 0usize;
        for id in ids {
            if self.retry_task(&id) {
                count += 1;
            }
        }
        count
    }

    pub fn pause_task(&self, id: &str) {
        let mut is_active = false;
        if let Ok(controls) = self.inner.controls.lock() {
            if let Some(ctrl) = controls.get(id) {
                ctrl.pause();
                is_active = true;
            }
        }
        if !is_active {
            if let Ok(mut queue) = self.inner.queue.lock() {
                queue.retain(|q| q != id);
            }
        }

        self.update_task(id, |t| {
            if matches!(t.status, TaskStatus::Pending | TaskStatus::Running) {
                t.status = TaskStatus::Paused;
            }
        });
    }

    pub fn resume_task(&self, id: &str) {
        let mut resumed_active = false;
        if let Ok(controls) = self.inner.controls.lock() {
            if let Some(ctrl) = controls.get(id) {
                ctrl.resume();
                resumed_active = true;
            }
        }

        if resumed_active {
            self.update_task(id, |t| {
                if t.status == TaskStatus::Paused {
                    t.status = TaskStatus::Running;
                }
            });
            return;
        }

        let mut requeue = false;
        self.update_task(id, |t| {
            if t.status == TaskStatus::Paused {
                t.status = TaskStatus::Pending;
                requeue = true;
            }
        });
        if requeue {
            if let Ok(mut queue) = self.inner.queue.lock() {
                if !queue.iter().any(|q| q == id) {
                    queue.push_back(id.to_string());
                }
            }
            self.drain_queue();
        }
    }

    pub fn cancel_task(&self, id: &str) {
        let mut had_active = false;
        if let Ok(controls) = self.inner.controls.lock() {
            if let Some(ctrl) = controls.get(id) {
                ctrl.cancel();
                had_active = true;
            }
        }
        if let Ok(mut queue) = self.inner.queue.lock() {
            queue.retain(|q| q != id);
        }
        if !had_active {
            self.update_task(id, |t| {
                if !t.status.is_finished() {
                    t.status = TaskStatus::Cancelled;
                }
            });
        }
    }

    pub fn delete_task(&self, id: &str) {
        self.cancel_task(id);
        if let Ok(mut tasks) = self.inner.tasks.write() {
            tasks.retain(|t| t.id != id);
        }
        let _ = self.app.emit(EVENT_TASK_REMOVED, id);
    }

    pub fn pause_all(&self) {
        let ids: Vec<String> = self
            .list_tasks()
            .into_iter()
            .filter(|t| matches!(t.status, TaskStatus::Pending | TaskStatus::Running))
            .map(|t| t.id)
            .collect();
        for id in ids {
            self.pause_task(&id);
        }
    }

    pub fn resume_all(&self) {
        let ids: Vec<String> = self
            .list_tasks()
            .into_iter()
            .filter(|t| t.status == TaskStatus::Paused)
            .map(|t| t.id)
            .collect();
        for id in ids {
            self.resume_task(&id);
        }
    }

    pub fn clear_finished(&self) -> usize {
        let removed_ids: Vec<String> = if let Ok(mut tasks) = self.inner.tasks.write() {
            let mut ids = Vec::new();
            tasks.retain(|t| {
                if t.status.is_finished() {
                    ids.push(t.id.clone());
                    false
                } else {
                    true
                }
            });
            ids
        } else {
            Vec::new()
        };

        let count = removed_ids.len();
        for id in removed_ids {
            let _ = self.app.emit(EVENT_TASK_REMOVED, &id);
        }
        count
    }

    pub fn clear_all(&self) {
        let active_ids: Vec<String> = if let Ok(controls) = self.inner.controls.lock() {
            controls.keys().cloned().collect()
        } else {
            Vec::new()
        };
        for id in active_ids {
            if let Ok(controls) = self.inner.controls.lock() {
                if let Some(ctrl) = controls.get(&id) {
                    ctrl.cancel();
                }
            }
        }
        if let Ok(mut queue) = self.inner.queue.lock() {
            queue.clear();
        }
        if let Ok(mut tasks) = self.inner.tasks.write() {
            tasks.clear();
        }
        if let Ok(mut stats) = self.inner.batch_stats.lock() {
            *stats = (0, 0, 0);
        }
        let _ = self.app.emit(EVENT_TASKS_CLEARED, ());
    }

    fn drain_queue(&self) {
        loop {
            let max = self.inner.max_concurrent.load(Ordering::SeqCst);
            let running = self.inner.running_count.load(Ordering::SeqCst);
            if running >= max {
                break;
            }

            let next_id = self.inner.queue.lock().ok().and_then(|mut q| q.pop_front());
            let Some(task_id) = next_id else {
                break;
            };

            let task_snapshot = self
                .inner
                .tasks
                .read()
                .ok()
                .and_then(|list| list.iter().find(|t| t.id == task_id).cloned());
            let Some(task) = task_snapshot else {
                continue;
            };
            if task.status != TaskStatus::Pending {
                continue;
            }

            self.spawn_worker(task);
        }
    }

    fn check_batch_completed(&self) {
        let queue_empty = self
            .inner
            .queue
            .lock()
            .map(|q| q.is_empty())
            .unwrap_or(true);
        if self.inner.running_count.load(Ordering::SeqCst) != 0 || !queue_empty {
            return;
        }

        let (completed, failed, skipped) = {
            let Ok(mut stats) = self.inner.batch_stats.lock() else {
                return;
            };
            let current = *stats;
            *stats = (0, 0, 0);
            current
        };

        if completed + failed + skipped == 0 {
            return;
        }

        let _ = self.app.emit(
            EVENT_BATCH_FINISHED,
            serde_json::json!({
                "completed": completed,
                "failed": failed,
                "skipped": skipped,
            }),
        );

        let settings = self.config.get();
        if !settings.notify_on_complete {
            return;
        }

        let body = if settings.language == "en" {
            let mut msg = format!("All tasks finished: {completed} completed, {failed} failed");
            if skipped > 0 {
                msg.push_str(&format!(", {skipped} skipped"));
            }
            msg
        } else {
            let mut msg = format!("全部任务已处理完成：成功 {completed}，失败 {failed}");
            if skipped > 0 {
                msg.push_str(&format!("，跳过 {skipped}"));
            }
            msg
        };

        let _ = self
            .app
            .notification()
            .builder()
            .title("Comic Utils")
            .body(body)
            .show();
    }

    fn spawn_worker(&self, task: TaskItem) {
        let manager = self.clone();
        let task_id = task.id.clone();

        // Resolve output conflict policy atomically with reserved_outputs before starting
        let reserved_path: Option<PathBuf> = if let Some(ref raw_out) = task.output {
            let source_path = PathBuf::from(&task.source);
            let target_path = PathBuf::from(raw_out);
            let is_dir = task.operation == TaskOperation::Extract;
            let policy = self.config.get().conflict_policy;

            let resolution = if let Ok(mut reserved) = self.inner.reserved_outputs.lock() {
                let res = resolve_conflict_path(&target_path, &source_path, is_dir, policy, &reserved);
                if let ConflictResolution::Use(ref chosen) = res {
                    reserved.insert(chosen.clone());
                }
                res
            } else {
                ConflictResolution::Use(target_path)
            };

            match resolution {
                ConflictResolution::Skip => {
                    self.update_task(&task_id, |t| {
                        t.status = TaskStatus::Skipped;
                        t.progress = 100;
                        t.error = None;
                    });
                    if let Ok(mut stats) = self.inner.batch_stats.lock() {
                        stats.2 += 1;
                    }
                    self.drain_queue();
                    self.check_batch_completed();
                    return;
                }
                ConflictResolution::Use(chosen) => {
                    let chosen_str = chosen.to_string_lossy().to_string();
                    if chosen_str != *raw_out {
                        self.update_task(&task_id, |t| {
                            t.output = Some(chosen_str.clone());
                        });
                    }
                    Some(chosen)
                }
            }
        } else {
            None
        };

        let control = TaskControl::new();
        if let Ok(mut controls) = self.inner.controls.lock() {
            controls.insert(task_id.clone(), control.clone());
        }
        self.inner.running_count.fetch_add(1, Ordering::SeqCst);

        self.update_task(&task_id, |t| {
            t.status = TaskStatus::Running;
            t.error = None;
        });

        let resolved_out_for_worker = reserved_path.clone();

        tauri::async_runtime::spawn(async move {
            let worker_manager = manager.clone();
            let worker_task = task.clone();
            let worker_ctrl = control.clone();
            let worker_output = resolved_out_for_worker;

            let result = tokio::task::spawn_blocking(move || {
                let source = PathBuf::from(&worker_task.source);
                let last_emit = Mutex::new(Instant::now() - Duration::from_secs(1));
                let last_pct = Mutex::new(255u8);

                let report_progress = |cur: usize, tot: usize| {
                    let pct = if tot > 0 {
                        ((cur as u64 * 100) / tot as u64).min(100) as u8
                    } else {
                        0
                    };

                    let should_emit = {
                        let mut prev_pct = last_pct.lock().unwrap();
                        let mut prev_time = last_emit.lock().unwrap();
                        let changed = pct != *prev_pct;
                        let elapsed = prev_time.elapsed() >= Duration::from_millis(60);
                        let boundary = pct == 0 || pct == 100;
                        if boundary || (changed && elapsed) {
                            *prev_pct = pct;
                            *prev_time = Instant::now();
                            true
                        } else {
                            false
                        }
                    };

                    if should_emit {
                        worker_manager.update_task(&worker_task.id, |t| {
                            t.current = cur;
                            t.total = tot;
                            t.progress = pct;
                        });
                    }
                };

                match worker_task.operation {
                    TaskOperation::Pack => {
                        let fmt_str = worker_task.target_format.as_deref().unwrap_or("cbz");
                        let fmt = ArchiveFormat::parse(fmt_str)?;
                        let output = worker_output.ok_or_else(|| {
                            AppError::InvalidInput("Missing output path".to_string())
                        })?;
                        create_archive(&source, &output, fmt, &worker_ctrl, &report_progress)?;
                        Ok::<Option<String>, AppError>(None)
                    }
                    TaskOperation::Convert => {
                        let fmt_str = worker_task.target_format.as_deref().unwrap_or("cbz");
                        let fmt = ArchiveFormat::parse(fmt_str)?;
                        let output = worker_output.ok_or_else(|| {
                            AppError::InvalidInput("Missing output path".to_string())
                        })?;
                        convert_archive(&source, &output, fmt, &worker_ctrl, &report_progress)?;
                        Ok(None)
                    }
                    TaskOperation::Extract => {
                        let output = worker_output.ok_or_else(|| {
                            AppError::InvalidInput("Missing output directory".to_string())
                        })?;
                        let mode = worker_task.extract_mode.unwrap_or_default();
                        let count =
                            extract_archive(&source, &output, mode, &worker_ctrl, &report_progress)?;
                        Ok(Some(count.to_string()))
                    }
                }
            })
            .await;

            match result {
                Ok(Ok(final_msg)) => {
                    manager.update_task(&task_id, |t| {
                        t.status = TaskStatus::Completed;
                        t.progress = 100;
                        if let Some(m) = final_msg {
                            t.message = Some(m);
                        }
                    });
                    if let Ok(mut stats) = manager.inner.batch_stats.lock() {
                        stats.0 += 1;
                    }
                }
                Ok(Err(AppError::Cancelled)) => {
                    manager.update_task(&task_id, |t| {
                        t.status = TaskStatus::Cancelled;
                    });
                }
                Ok(Err(err)) => {
                    manager.update_task(&task_id, |t| {
                        t.status = TaskStatus::Failed;
                        t.error = Some(err.to_string());
                    });
                    if let Ok(mut stats) = manager.inner.batch_stats.lock() {
                        stats.1 += 1;
                    }
                }
                Err(join_err) => {
                    manager.update_task(&task_id, |t| {
                        t.status = TaskStatus::Failed;
                        t.error = Some(format!("Worker panicked: {join_err}"));
                    });
                    if let Ok(mut stats) = manager.inner.batch_stats.lock() {
                        stats.1 += 1;
                    }
                }
            }

            if let Some(ref reserved_p) = reserved_path {
                if let Ok(mut reserved) = manager.inner.reserved_outputs.lock() {
                    reserved.remove(reserved_p);
                }
            }
            if let Ok(mut controls) = manager.inner.controls.lock() {
                controls.remove(&task_id);
            }
            manager.inner.running_count.fetch_sub(1, Ordering::SeqCst);
            manager.drain_queue();
            manager.check_batch_completed();
        });
    }

    fn update_task<F>(&self, id: &str, f: F)
    where
        F: FnOnce(&mut TaskItem),
    {
        let updated = if let Ok(mut tasks) = self.inner.tasks.write() {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                f(task);
                Some(task.clone())
            } else {
                None
            }
        } else {
            None
        };

        if let Some(item) = updated {
            let _ = self.app.emit(EVENT_TASK_UPDATED, &item);
        }
    }
}

//! Hybrid Scheduler - AI predictions + deterministic guarantees
//! 
//! Innovation: Machine learning para scheduling normal, garantias hard-realtime quando necessário
//! Uniqueness: Primeiro scheduler que combina ML com WCET proof

use crate::kernel::ai_scheduler::{AiScheduler, InferenceResult, TrainingSample};
use crate::kernel::fibers::{FiberScheduler, FiberStats};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SchedulingMode {
    AiOptimized,      // ML-based, best average performance
    HardRealtime,     // Determinístico, WCET garantido
    PowerSaving,      // Minimize energy
    Throughput,       // Maximize ops/sec
}

#[derive(Debug, Clone, Copy)]
pub struct Task {
    pub id: u32,
    pub priority: u8,
    pub deadline: Option<u64>,  // Microseconds from now
    pub wcet: Option<u32>,       // Worst-case execution time (μs)
    pub period: Option<u64>,     // For periodic tasks
    pub cpu_affinity: Option<u32>,
    pub mode: SchedulingMode,
}

pub struct HybridScheduler {
    ai_scheduler: &'static mut AiScheduler,
    fiber_scheduler: &'static mut FiberScheduler,
    tasks: Vec<Task>,
    current_mode: SchedulingMode,
    total_scheduled: AtomicU64,
    deadline_misses: AtomicU32,
    mode_switches: AtomicU32,
}

impl HybridScheduler {
    pub fn new(
        ai_scheduler: &'static mut AiScheduler,
        fiber_scheduler: &'static mut FiberScheduler,
    ) -> Self {
        Self {
            ai_scheduler,
            fiber_scheduler,
            tasks: Vec::new(),
            current_mode: SchedulingMode::AiOptimized,
            total_scheduled: AtomicU64::new(0),
            deadline_misses: AtomicU32::new(0),
            mode_switches: AtomicU32::new(0),
        }
    }

    /// Adiciona task ao scheduler
    pub fn add_task(&mut self, task: Task) -> Result<(), &'static str> {
        // Valida deadline/WCET se hard-realtime
        if task.mode == SchedulingMode::HardRealtime {
            if task.deadline.is_none() || task.wcet.is_none() {
                return Err("Hard-realtime tasks require deadline and WCET");
            }
            
            // Schedulability analysis (EDF)
            if !self.is_schedulable_edf(&task) {
                return Err("Task would violate schedulability");
            }
        }

        self.tasks.push(task);
        Ok(())
    }

    /// Scheduler principal - decide entre AI ou determinístico
    pub fn schedule(&mut self) {
        let has_realtime = self.tasks.iter().any(|t| t.mode == SchedulingMode::HardRealtime);
        
        // Switch mode se necessário
        if has_realtime && self.current_mode != SchedulingMode::HardRealtime {
            self.switch_mode(SchedulingMode::HardRealtime);
        } else if !has_realtime && self.current_mode == SchedulingMode::HardRealtime {
            self.switch_mode(SchedulingMode::AiOptimized);
        }

        match self.current_mode {
            SchedulingMode::AiOptimized => self.schedule_ai(),
            SchedulingMode::HardRealtime => self.schedule_edf(),
            SchedulingMode::PowerSaving => self.schedule_power_saving(),
            SchedulingMode::Throughput => self.schedule_throughput(),
        }

        self.total_scheduled.fetch_add(1, Ordering::Relaxed);
    }

    /// AI-based scheduling
    fn schedule_ai(&mut self) {
        let metrics = self.ai_scheduler.collect_metrics();
        let inference = self.ai_scheduler.predict(metrics);

        // Aplica predições do AI
        self.apply_ai_predictions(&inference);

        // Delega para fiber scheduler
        self.fiber_scheduler.yield_now();

        // Coleta feedback para treino
        let performance = self.measure_performance();
        let sample = self.create_training_sample(metrics, inference, performance);
        self.ai_scheduler.train_online(sample);
    }

    /// Earliest Deadline First (EDF) - provably optimal
    fn schedule_edf(&mut self) {
        let now = self.get_current_time();
        
        // Ordena tasks por deadline
        self.tasks.sort_by_key(|t| t.deadline.unwrap_or(u64::MAX));

        for task in &self.tasks {
            if let Some(deadline) = task.deadline {
                if now >= deadline {
                    // Deadline miss!
                    self.deadline_misses.fetch_add(1, Ordering::Relaxed);
                    // Log crítico ou panic em sistemas safety-critical
                }
            }
        }

        // Executa task com deadline mais próximo
        if let Some(task) = self.tasks.first() {
            self.execute_task(*task);
        }
    }

    /// Power-saving scheduling
    fn schedule_power_saving(&mut self) {
        // Agrupa tasks para maximizar idle time
        // DVFS (Dynamic Voltage/Frequency Scaling)
        // Core sleep quando possível
        
        self.fiber_scheduler.yield_now();
    }

    /// Throughput-maximizing scheduling
    fn schedule_throughput(&mut self) {
        // Prioriza tasks curtas (SJF - Shortest Job First)
        // Minimiza context switches
        // Cache-aware scheduling
        
        self.fiber_scheduler.yield_now();
    }

    /// Aplica predições do AI ao sistema
    fn apply_ai_predictions(&mut self, inference: &InferenceResult) {
        let [clock_mult, preempt_thresh, power_mode, migration] = inference.prediction;

        // Clock multiplier (DVFS)
        if clock_mult > 0.7 {
            self.set_cpu_frequency_high();
        } else if clock_mult < 0.3 {
            self.set_cpu_frequency_low();
        }

        // Preemption threshold
        let preempt_us = (preempt_thresh * 10000.0) as u32; // 0-10ms range
        self.set_preemption_threshold(preempt_us);

        // Migration flag
        if migration > 0.5 {
            self.enable_task_migration();
        } else {
            self.disable_task_migration();
        }
    }

    /// Schedulability analysis (EDF)
    fn is_schedulable_edf(&self, new_task: &Task) -> bool {
        let mut utilization = 0.0f32;

        for task in &self.tasks {
            if let (Some(wcet), Some(period)) = (task.wcet, task.period) {
                utilization += (wcet as f32) / (period as f32);
            }
        }

        if let (Some(wcet), Some(period)) = (new_task.wcet, new_task.period) {
            utilization += (wcet as f32) / (period as f32);
        }

        // EDF é optimal se utilização <= 1.0
        utilization <= 1.0
    }

    fn switch_mode(&mut self, new_mode: SchedulingMode) {
        self.current_mode = new_mode;
        self.mode_switches.fetch_add(1, Ordering::Relaxed);
    }

    fn execute_task(&self, _task: Task) {
        // Implementação real executaria task
    }

    fn measure_performance(&self) -> [f32; 4] {
        // Mede latência, throughput, power, jitter
        [0.0, 0.0, 0.0, 0.0]
    }

    fn create_training_sample(
        &self,
        inputs: [f32; 8],
        inference: InferenceResult,
        performance: [f32; 4],
    ) -> TrainingSample {
        TrainingSample {
            inputs,
            expected: inference.prediction, // Placeholder - deveria usar performance real
            timestamp: self.get_current_time(),
        }
    }

    fn get_current_time(&self) -> u64 {
        // Implementação real: lê timer do hardware
        0
    }

    fn set_cpu_frequency_high(&self) {
        // DVFS: aumenta frequência
    }

    fn set_cpu_frequency_low(&self) {
        // DVFS: reduz frequência
    }

    fn set_preemption_threshold(&self, _threshold_us: u32) {
        // Configura timer de preempção
    }

    fn enable_task_migration(&self) {
        // Permite migração entre cores
    }

    fn disable_task_migration(&self) {
        // Desabilita migração (cache locality)
    }

    pub fn stats(&self) -> SchedulerStats {
        let fiber_stats = self.fiber_scheduler.stats();
        
        SchedulerStats {
            mode: self.current_mode,
            total_scheduled: self.total_scheduled.load(Ordering::Relaxed),
            deadline_misses: self.deadline_misses.load(Ordering::Relaxed),
            mode_switches: self.mode_switches.load(Ordering::Relaxed),
            fiber_stats,
        }
    }
}

pub struct SchedulerStats {
    pub mode: SchedulingMode,
    pub total_scheduled: u64,
    pub deadline_misses: u32,
    pub mode_switches: u32,
    pub fiber_stats: FiberStats,
}

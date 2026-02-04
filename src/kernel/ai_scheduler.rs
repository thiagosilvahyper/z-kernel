//! AI-Native Scheduler - First kernel with ML-based auto-optimization

use core::sync::atomic::{AtomicU32, Ordering};
use micromath::F32Ext;
use heapless::Vec;

// ✅ CORREÇÃO: Imports específicos ao invés de wildcard
// use cortex_a::registers::*;  // ❌ Removido

/// Scheduler AI-Native - Primeiro kernel com auto-otimização baseada em ML
pub struct AiScheduler {
    pub model: AiSchedulerModel,
    pub training_data: Vec<TrainingSample, 1024>,
    pub inference_cache: heapless::FnvIndexMap<u64, InferenceResult, 256>,
    pub performance_history: Vec<PerformanceMetric, 512>,
}

#[derive(Clone)]
pub struct AiSchedulerModel {
    // Tiny Neural Network: 8 entradas, 4 saídas, 16 neurônios ocultos
    weights_input: [[f32; 8]; 16],    // Camada de entrada
    weights_hidden: [[f32; 16]; 8],   // Camada oculta  
    weights_output: [[f32; 8]; 4],    // Camada de saída
    biases: [f32; 4],                 // Biases de saída
    learning_rate: f32,
}

#[derive(Clone, Copy)]
pub struct TrainingSample {
    pub inputs: [f32; 8],    // [cpu_load, memory_pressure, io_wait, latency, power, temp, cache_miss, interrupt_rate]
    pub expected: [f32; 4],  // [clock_multiplier, preempt_threshold, power_mode, migration_flag]
    pub timestamp: u64,
}

#[derive(Clone, Copy)]
pub struct InferenceResult {
    pub prediction: [f32; 4],
    pub confidence: f32,
    pub performance_gain: f32,
}

#[derive(Clone, Copy)]
pub struct PerformanceMetric {
    pub latency: u32,
    pub throughput: u32,
    pub power: u32,
    pub jitter: u32,
    pub timestamp: u64,
}

impl AiScheduler {
    pub const fn new() -> Self {
        Self {
            model: AiSchedulerModel::new(),
            training_data: Vec::new(),
            inference_cache: heapless::FnvIndexMap::new(),
            performance_history: Vec::new(),
        }
    }

    /// Inferência - prediz parâmetros de scheduling ideais
    pub fn predict(&mut self, inputs: [f32; 8]) -> InferenceResult {
        let hash = self.hash_inputs(&inputs);
        
        // Cache hit?
        if let Some(cached) = self.inference_cache.get(&hash) {
            return *cached;
        }

        // Forward pass
        let hidden = self.forward_layer(&inputs, &self.model.weights_input);
        let hidden_activated = self.relu(&hidden);
        let output_raw = self.forward_layer_hidden(&hidden_activated, &self.model.weights_output);
        
        let mut output = [0.0f32; 4];
        for i in 0..4 {
            output[i] = output_raw[i] + self.model.biases[i];
        }
        
        let output_activated = self.sigmoid(&output);
        
        let confidence = self.calculate_confidence(&output_activated);
        
        let result = InferenceResult {
            prediction: output_activated,
            confidence,
            performance_gain: 0.0,
        };

        let _ = self.inference_cache.insert(hash, result);
        
        result
    }

    /// Treino online - atualiza modelo baseado em performance real
    pub fn train_online(&mut self, sample: TrainingSample) {
        if self.training_data.len() >= 1024 {
            self.training_data.remove(0);
        }
        let _ = self.training_data.push(sample);

        if self.training_data.len() % 32 == 0 {
            self.update_weights();
        }
    }

    fn update_weights(&mut self) {
        let batch_size = 32.min(self.training_data.len());
        let start = self.training_data.len().saturating_sub(batch_size);

        for sample in &self.training_data[start..] {
            let hidden = self.forward_layer(&sample.inputs, &self.model.weights_input);
            let hidden_activated = self.relu(&hidden);
            let output_raw = self.forward_layer_hidden(&hidden_activated, &self.model.weights_output);
            
            let mut output = [0.0f32; 4];
            for i in 0..4 {
                output[i] = output_raw[i] + self.model.biases[i];
            }
            
            let output_activated = self.sigmoid(&output);

            let mut output_error = [0.0f32; 4];
            for i in 0..4 {
                output_error[i] = sample.expected[i] - output_activated[i];
            }

            for i in 0..4 {
                self.model.biases[i] += self.model.learning_rate * output_error[i];
                for j in 0..8 {
                    self.model.weights_output[j][i] += 
                        self.model.learning_rate * output_error[i] * hidden_activated[j];
                }
            }
        }
    }

    fn forward_layer(&self, inputs: &[f32; 8], weights: &[[f32; 8]; 16]) -> [f32; 16] {
        let mut output = [0.0f32; 16];
        for i in 0..16 {
            for j in 0..8 {
                output[i] += inputs[j] * weights[i][j];
            }
        }
        output
    }

    fn forward_layer_hidden(&self, hidden: &[f32; 16], weights: &[[f32; 8]; 4]) -> [f32; 4] {
        let mut output = [0.0f32; 4];
        for i in 0..4 {
            for j in 0..8 {
                if j < hidden.len() {
                    output[i] += hidden[j] * weights[j][i];
                }
            }
        }
        output
    }

    fn relu(&self, x: &[f32; 16]) -> [f32; 16] {
        let mut result = [0.0f32; 16];
        for i in 0..16 {
            result[i] = if x[i] > 0.0 { x[i] } else { 0.0 };
        }
        result
    }

    fn sigmoid(&self, x: &[f32; 4]) -> [f32; 4] {
        let mut result = [0.0f32; 4];
        for i in 0..4 {
            result[i] = 1.0 / (1.0 + (-x[i]).exp());
        }
        result
    }

    fn calculate_confidence(&self, output: &[f32; 4]) -> f32 {
        let mut sum = 0.0;
        for &val in output {
            sum += val * val;
        }
        (sum / 4.0).sqrt()
    }

    fn hash_inputs(&self, inputs: &[f32; 8]) -> u64 {
        let mut hash = 0u64;
        for &val in inputs {
            let bits = val.to_bits() as u64;
            hash = hash.wrapping_mul(31).wrapping_add(bits);
        }
        hash
    }

    /// Coleta métricas do sistema para treino
    pub fn collect_metrics(&self) -> [f32; 8] {
        let cpu_load = self.get_cpu_load();
        let memory_pressure = self.get_memory_pressure();
        let io_wait = self.get_io_wait();
        let latency = self.get_latency();
        let power = self.get_power_consumption();
        let temp = self.get_temperature();
        let cache_miss = self.get_cache_miss_rate();
        let interrupt_rate = self.get_interrupt_rate();

        [cpu_load, memory_pressure, io_wait, latency, power, temp, cache_miss, interrupt_rate]
    }

    fn get_cpu_load(&self) -> f32 {
        // TODO: Implementação real via performance counters
        0.5
    }

    fn get_memory_pressure(&self) -> f32 {
        0.3
    }

    fn get_io_wait(&self) -> f32 {
        0.1
    }

    fn get_latency(&self) -> f32 {
        0.2
    }

    fn get_power_consumption(&self) -> f32 {
        0.4
    }

    fn get_temperature(&self) -> f32 {
        0.35
    }

    fn get_cache_miss_rate(&self) -> f32 {
        0.15
    }

    fn get_interrupt_rate(&self) -> f32 {
        0.25
    }
}

impl AiSchedulerModel {
    pub const fn new() -> Self {
        Self {
            weights_input: [[0.01; 8]; 16],
            weights_hidden: [[0.01; 16]; 8],
            weights_output: [[0.01; 8]; 4],
            biases: [0.0; 4],
            learning_rate: 0.001,
        }
    }
}

static mut AI_SCHEDULER: AiScheduler = AiScheduler::new();

pub fn init() {
    unsafe {
        AI_SCHEDULER = AiScheduler::new();
    }
}

pub fn get_scheduler() -> &'static mut AiScheduler {
    unsafe { &mut AI_SCHEDULER }
}

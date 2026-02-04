use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use heapless::Vec;

/// Multikernel - cada core roda uma instância independente do kernel
pub struct Multikernel {
    pub core_id: u32,
    pub message_queue: MessageQueue,
    pub shared_state: &'static SharedState,
}

pub struct MessageQueue {
    messages: [Message; 256],
    read_idx: AtomicU32,
    write_idx: AtomicU32,
}

#[derive(Clone, Copy)]
pub struct Message {
    pub msg_type: MessageType,
    pub sender_core: u32,
    pub data: [u64; 8],
    pub timestamp: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MessageType {
    TaskMigration,
    MemoryRequest,
    CacheSync,
    InterruptForward,
    PerformanceMetric,
    PowerCommand,
}

pub struct SharedState {
    pub global_time: AtomicU64,
    pub memory_allocator: MemoryAllocator,
    pub performance_counters: [AtomicU64; 16],
}

pub struct MemoryAllocator {
    // Lock-free memory allocator para multikernel
    pub free_blocks: AtomicU64,
    pub block_size: usize,
}

impl Multikernel {
    pub const fn new(core_id: u32, shared_state: &'static SharedState) -> Self {
        Self {
            core_id,
            message_queue: MessageQueue::new(),
            shared_state,
        }
    }

    /// Envia mensagem para outro core (lock-free)
    pub fn send_message(&self, target_core: u32, msg: Message) -> Result<(), ()> {
        // Implementação simplificada - na prática usa FIFO lock-free
        if target_core >= 4 {
            return Err(());
        }

        unsafe {
            let queue = &CORE_QUEUES[target_core as usize];
            queue.push(msg)
        }
    }

    /// Recebe mensagens pendentes
    pub fn receive_messages(&mut self) -> Vec<Message, 32> {
        self.message_queue.drain()
    }

    /// Sincroniza cache entre cores (CRITICAL para multikernel)
    pub fn sync_cache(&self) {
        unsafe {
            core::arch::asm!(
                "dc cvac, {0}",
                "dsb sy",
                "ic iallu",
                "dsb sy",
                "isb",
                in(reg) 0,
            );
        }
    }

    /// Migra task para outro core
    pub fn migrate_task(&self, task_id: u64, target_core: u32) -> Result<(), ()> {
        let msg = Message {
            msg_type: MessageType::TaskMigration,
            sender_core: self.core_id,
            data: [task_id, 0, 0, 0, 0, 0, 0, 0],
            timestamp: self.shared_state.global_time.load(Ordering::Relaxed),
        };

        self.send_message(target_core, msg)?;
        self.sync_cache();
        
        Ok(())
    }
}

impl MessageQueue {
    pub const fn new() -> Self {
        Self {
            messages: [Message::empty(); 256],
            read_idx: AtomicU32::new(0),
            write_idx: AtomicU32::new(0),
        }
    }

    pub fn push(&self, msg: Message) -> Result<(), ()> {
        let write = self.write_idx.load(Ordering::Acquire);
        let next_write = (write + 1) % 256;
        let read = self.read_idx.load(Ordering::Acquire);

        if next_write == read {
            return Err(()); // Queue full
        }

        unsafe {
            let ptr = self.messages.as_ptr().add(write as usize) as *mut Message;
            core::ptr::write_volatile(ptr, msg);
        }

        self.write_idx.store(next_write, Ordering::Release);
        Ok(())
    }

    pub fn drain(&self) -> Vec<Message, 32> {
        let mut result = Vec::new();
        
        loop {
            let read = self.read_idx.load(Ordering::Acquire);
            let write = self.write_idx.load(Ordering::Acquire);

            if read == write {
                break;
            }

            unsafe {
                let ptr = self.messages.as_ptr().add(read as usize);
                let msg = core::ptr::read_volatile(ptr);
                let _ = result.push(msg);
            }

            let next_read = (read + 1) % 256;
            self.read_idx.store(next_read, Ordering::Release);

            if result.len() >= 32 {
                break;
            }
        }

        result
    }
}

impl Message {
    const fn empty() -> Self {
        Self {
            msg_type: MessageType::TaskMigration,
            sender_core: 0,
            data: [0; 8],
            timestamp: 0,
        }
    }
}

// Global state compartilhado entre todos os cores
static mut SHARED_STATE: SharedState = SharedState {
    global_time: AtomicU64::new(0),
    memory_allocator: MemoryAllocator {
        free_blocks: AtomicU64::new(0xFFFFFFFFFFFFFFFF),
        block_size: 4096,
    },
    performance_counters: [
        AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0),
        AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0),
        AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0),
        AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0),
    ],
};

static mut CORE_QUEUES: [MessageQueue; 4] = [
    MessageQueue::new(),
    MessageQueue::new(),
    MessageQueue::new(),
    MessageQueue::new(),
];

pub fn init(core_id: u32) -> Multikernel {
    unsafe {
        Multikernel::new(core_id, &SHARED_STATE)
    }
}

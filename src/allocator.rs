//! Global Memory Allocator - Bump Allocator for Z-Kernel
//! 
//! Simple but fast allocator for embedded systems.
//! For production: consider buddy allocator or slab allocator.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicUsize, Ordering};

const HEAP_SIZE: usize = 4 * 1024 * 1024; // 4 MB heap
const HEAP_ALIGN: usize = 16;

#[repr(align(16))]
struct HeapMemory {
    data: [u8; HEAP_SIZE],
}

static mut HEAP: HeapMemory = HeapMemory {
    data: [0; HEAP_SIZE],
};

pub struct BumpAllocator {
    heap_start: AtomicUsize,
    heap_end: AtomicUsize,
    next: AtomicUsize,
    allocations: AtomicUsize,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        Self {
            heap_start: AtomicUsize::new(0),
            heap_end: AtomicUsize::new(0),
            next: AtomicUsize::new(0),
            allocations: AtomicUsize::new(0),
        }
    }

    pub unsafe fn init(&self, heap_start: usize, heap_size: usize) {
        self.heap_start.store(heap_start, Ordering::SeqCst);
        self.heap_end.store(heap_start + heap_size, Ordering::SeqCst);
        self.next.store(heap_start, Ordering::SeqCst);
    }

    pub fn used(&self) -> usize {
        let start = self.heap_start.load(Ordering::Relaxed);
        let next = self.next.load(Ordering::Relaxed);
        next.saturating_sub(start)
    }

    pub fn available(&self) -> usize {
        let end = self.heap_end.load(Ordering::Relaxed);
        let next = self.next.load(Ordering::Relaxed);
        end.saturating_sub(next)
    }

    pub fn allocations(&self) -> usize {
        self.allocations.load(Ordering::Relaxed)
    }
}

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let align = layout.align();

        loop {
            let current = self.next.load(Ordering::Acquire);
            
            // Align to requested boundary
            let aligned = (current + align - 1) & !(align - 1);
            let new_next = aligned + size;

            // Check bounds
            let heap_end = self.heap_end.load(Ordering::Relaxed);
            if new_next > heap_end {
                return null_mut(); // OOM
            }

            // Try to claim this range atomically
            match self.next.compare_exchange(
                current,
                new_next,
                Ordering::SeqCst,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    self.allocations.fetch_add(1, Ordering::Relaxed);
                    return aligned as *mut u8;
                }
                Err(_) => {
                    // Another thread won, retry
                    continue;
                }
            }
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocator doesn't free memory
        // For production, use buddy allocator or slab allocator
    }
}

#[global_allocator]
static ALLOCATOR: BumpAllocator = BumpAllocator::new();

pub unsafe fn init_heap() {
    let heap_start = &HEAP.data as *const u8 as usize;
    ALLOCATOR.init(heap_start, HEAP_SIZE);
}

pub fn heap_stats() -> (usize, usize, usize) {
    (ALLOCATOR.used(), ALLOCATOR.available(), ALLOCATOR.allocations())
}

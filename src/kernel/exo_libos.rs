use core::ptr;

/// Exokernel - expõe recursos de hardware diretamente às aplicações
pub struct ExokernelInterface {
    pub hw_resources: HardwareResources,
    pub capability_table: CapabilityTable,
}

pub struct HardwareResources {
    pub timer_base: usize,
    pub gpio_base: usize,
    pub uart_base: usize,
    pub dma_channels: [DmaChannel; 16],
    pub cache_control: CacheControl,
}

pub struct DmaChannel {
    pub base_addr: usize,
    pub allocated: bool,
    pub owner_pid: u32,
}

pub struct CacheControl {
    pub l1_data_base: usize,
    pub l1_instruction_base: usize,
    pub l2_base: usize,
}

/// Capability table - controla acesso aos recursos
pub struct CapabilityTable {
    entries: [CapabilityEntry; 1024],
    next_free: usize,
}

#[derive(Clone, Copy)]
pub struct CapabilityEntry {
    pub resource_type: ResourceType,
    pub resource_id: u64,
    pub permissions: Permissions,
    pub owner_pid: u32,
    pub valid: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ResourceType {
    Memory,
    DmaChannel,
    GpioPin,
    TimerChannel,
    InterruptLine,
    CacheRegion,
}

bitflags::bitflags! {
    pub struct Permissions: u32 {
        const READ = 0b00000001;
        const WRITE = 0b00000010;
        const EXECUTE = 0b00000100;
        const DIRECT_HW = 0b00001000;  // Acesso direto ao hardware
    }
}

impl ExokernelInterface {
    pub const fn new() -> Self {
        Self {
            hw_resources: HardwareResources::new(),
            capability_table: CapabilityTable::new(),
        }
    }

    /// Aloca recurso de hardware e retorna capability
    pub fn allocate_resource(&mut self, resource_type: ResourceType, pid: u32) -> Result<u64, ()> {
        match resource_type {
            ResourceType::DmaChannel => {
                for (i, channel) in self.hw_resources.dma_channels.iter_mut().enumerate() {
                    if !channel.allocated {
                        channel.allocated = true;
                        channel.owner_pid = pid;
                        
                        let cap_id = self.capability_table.create_capability(
                            resource_type,
                            i as u64,
                            Permissions::READ | Permissions::WRITE | Permissions::DIRECT_HW,
                            pid,
                        )?;
                        
                        return Ok(cap_id);
                    }
                }
                Err(())
            }
            ResourceType::GpioPin => {
                // GPIO allocation logic
                Ok(0)
            }
            _ => Err(()),
        }
    }

    /// Acesso direto ao hardware (zero-copy, zero-syscall)
    pub fn direct_hw_access(&self, capability_id: u64, offset: usize) -> Result<*mut u32, ()> {
        let cap = self.capability_table.get_capability(capability_id)?;
        
        if !cap.permissions.contains(Permissions::DIRECT_HW) {
            return Err(());
        }

        match cap.resource_type {
            ResourceType::DmaChannel => {
                let channel = &self.hw_resources.dma_channels[cap.resource_id as usize];
                Ok((channel.base_addr + offset) as *mut u32)
            }
            ResourceType::GpioPin => {
                Ok((self.hw_resources.gpio_base + offset) as *mut u32)
            }
            _ => Err(()),
        }
    }

    /// LibOS: fornece abstração opcional sobre exokernel
    pub fn libos_read(&self, capability_id: u64, buffer: &mut [u8]) -> Result<usize, ()> {
        let ptr = self.direct_hw_access(capability_id, 0)?;
        
        // Exemplo: leitura de UART
        unsafe {
            for (i, byte) in buffer.iter_mut().enumerate() {
                *byte = (ptr::read_volatile(ptr) & 0xFF) as u8;
            }
        }
        
        Ok(buffer.len())
    }
}

impl HardwareResources {
    const fn new() -> Self {
        Self {
            timer_base: 0xFE003000,
            gpio_base: 0xFE200000,
            uart_base: 0xFE201000,
            dma_channels: [DmaChannel::new(); 16],
            cache_control: CacheControl {
                l1_data_base: 0,
                l1_instruction_base: 0,
                l2_base: 0,
            },
        }
    }
}

impl DmaChannel {
    const fn new() -> Self {
        Self {
            base_addr: 0xFE007000,
            allocated: false,
            owner_pid: 0,
        }
    }
}

impl CapabilityTable {
    const fn new() -> Self {
        Self {
            entries: [CapabilityEntry::empty(); 1024],
            next_free: 0,
        }
    }

    fn create_capability(
        &mut self,
        resource_type: ResourceType,
        resource_id: u64,
        permissions: Permissions,
        owner_pid: u32,
    ) -> Result<u64, ()> {
        if self.next_free >= 1024 {
            return Err(());
        }

        let id = self.next_free as u64;
        self.entries[self.next_free] = CapabilityEntry {
            resource_type,
            resource_id,
            permissions,
            owner_pid,
            valid: true,
        };
        
        self.next_free += 1;
        Ok(id)
    }

    fn get_capability(&self, id: u64) -> Result<&CapabilityEntry, ()> {
        if id >= 1024 {
            return Err(());
        }
        
        let entry = &self.entries[id as usize];
        if !entry.valid {
            return Err(());
        }
        
        Ok(entry)
    }
}

impl CapabilityEntry {
    const fn empty() -> Self {
        Self {
            resource_type: ResourceType::Memory,
            resource_id: 0,
            permissions: Permissions::empty(),
            owner_pid: 0,
            valid: false,
        }
    }
}

static mut EXOKERNEL: ExokernelInterface = ExokernelInterface::new();

pub fn init() {
    unsafe {
        EXOKERNEL = ExokernelInterface::new();
    }
}

pub fn get_exokernel() -> &'static mut ExokernelInterface {
    unsafe { &mut EXOKERNEL }
}

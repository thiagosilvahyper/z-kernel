use core::sync::atomic::{AtomicU64, Ordering};
use heapless::FnvIndexMap;

/// Sistema de segurança baseado em capabilities (não em UID/GID)
pub struct CapabilitySystem {
    pub capabilities: FnvIndexMap<u64, Capability, 4096>,
    pub next_cap_id: AtomicU64,
    pub revocation_list: [u64; 256],
    pub revocation_count: usize,
}

#[derive(Clone, Copy)]
pub struct Capability {
    pub cap_type: CapabilityType,
    pub object_id: u64,
    pub rights: Rights,
    pub owner: u64,
    pub delegatable: bool,
    pub revoked: bool,
    pub expiration: u64,  // timestamp de expiração
}

#[derive(Clone, Copy, PartialEq)]
pub enum CapabilityType {
    Memory,
    FileDescriptor,
    NetworkSocket,
    DeviceDriver,
    Process,
    IpcChannel,
}

bitflags::bitflags! {
    pub struct Rights: u32 {
        const READ = 0b00000001;
        const WRITE = 0b00000010;
        const EXECUTE = 0b00000100;
        const GRANT = 0b00001000;      // Pode delegar capability
        const REVOKE = 0b00010000;     // Pode revogar
        const AMPLIFY = 0b00100000;    // Pode ampliar permissões
    }
}

impl CapabilitySystem {
    pub const fn new() -> Self {
        Self {
            capabilities: FnvIndexMap::new(),
            next_cap_id: AtomicU64::new(1),
            revocation_list: [0; 256],
            revocation_count: 0,
        }
    }

    /// Cria nova capability
    pub fn create_capability(
        &mut self,
        cap_type: CapabilityType,
        object_id: u64,
        rights: Rights,
        owner: u64,
        delegatable: bool,
        ttl_seconds: u64,
    ) -> Result<u64, ()> {
        let cap_id = self.next_cap_id.fetch_add(1, Ordering::Relaxed);
        
        let expiration = self.get_current_time() + (ttl_seconds * 1_000_000);
        
        let capability = Capability {
            cap_type,
            object_id,
            rights,
            owner,
            delegatable,
            revoked: false,
            expiration,
        };

        self.capabilities.insert(cap_id, capability).map_err(|_| ())?;
        Ok(cap_id)
    }

    /// Verifica se capability é válida
    pub fn verify_capability(&self, cap_id: u64, required_rights: Rights) -> Result<&Capability, ()> {
        let cap = self.capabilities.get(&cap_id).ok_or(())?;

        if cap.revoked {
            return Err(());
        }

        if cap.expiration < self.get_current_time() {
            return Err(());
        }

        if !cap.rights.contains(required_rights) {
            return Err(());
        }

        Ok(cap)
    }

    /// Delega capability (se permitido)
    pub fn delegate_capability(
        &mut self,
        parent_cap_id: u64,
        new_owner: u64,
        reduced_rights: Rights,
    ) -> Result<u64, ()> {
        let parent_cap = self.verify_capability(parent_cap_id, Rights::GRANT)?;
        
        if !parent_cap.delegatable {
            return Err(());
        }

        // Direitos do filho não podem exceder os do pai
        let child_rights = parent_cap.rights & reduced_rights;

        let child_cap_id = self.create_capability(
            parent_cap.cap_type,
            parent_cap.object_id,
            child_rights,
            new_owner,
            false,  // Filhos não podem delegar por padrão
            (parent_cap.expiration - self.get_current_time()) / 1_000_000,
        )?;

        Ok(child_cap_id)
    }

    /// Revoga capability
    pub fn revoke_capability(&mut self, cap_id: u64, revoker: u64) -> Result<(), ()> {
        let cap = self.capabilities.get_mut(&cap_id).ok_or(())?;

        // Apenas o owner ou alguém com direito de revoke pode revogar
        if cap.owner != revoker && !cap.rights.contains(Rights::REVOKE) {
            return Err(());
        }

        cap.revoked = true;
        
        if self.revocation_count < 256 {
            self.revocation_list[self.revocation_count] = cap_id;
            self.revocation_count += 1;
        }

        Ok(())
    }

    /// Limpa capabilities expiradas
    pub fn gc_expired_capabilities(&mut self) {
        let now = self.get_current_time();
        let mut to_remove = heapless::Vec::<u64, 256>::new();

        for (&cap_id, cap) in self.capabilities.iter() {
            if cap.expiration < now || cap.revoked {
                let _ = to_remove.push(cap_id);
            }
        }

        for cap_id in to_remove {
            self.capabilities.remove(&cap_id);
        }
    }

    fn get_current_time(&self) -> u64 {
        // Implementação real via timer
        unsafe {
            let timer_lo = core::ptr::read_volatile(0xFE003004 as *const u32) as u64;
            let timer_hi = core::ptr::read_volatile(0xFE003008 as *const u32) as u64;
            (timer_hi << 32) | timer_lo
        }
    }
}

static mut CAPABILITY_SYSTEM: CapabilitySystem = CapabilitySystem::new();

pub fn init() {
    unsafe {
        CAPABILITY_SYSTEM = CapabilitySystem::new();
    }
}

pub fn get_capability_system() -> &'static mut CapabilitySystem {
    unsafe { &mut CAPABILITY_SYSTEM }
}

/// Exemplo de uso: acesso a memória via capability
pub fn access_memory(cap_id: u64, offset: usize, value: u32) -> Result<(), ()> {
    let cap_sys = get_capability_system();
    let cap = cap_sys.verify_capability(cap_id, Rights::WRITE)?;

    if cap.cap_type != CapabilityType::Memory {
        return Err(());
    }

    unsafe {
        let ptr = (cap.object_id as usize + offset) as *mut u32;
        core::ptr::write_volatile(ptr, value);
    }

    Ok(())
}

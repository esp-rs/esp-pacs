#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_ctrl(self) -> ICACHE_CTRL {
        unsafe { <ICACHE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_ctrl1(self) -> ICACHE_CTRL1 {
        unsafe { <ICACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_tag_power_ctrl(self) -> ICACHE_TAG_POWER_CTRL {
        unsafe { <ICACHE_TAG_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x28 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_ctrl(self) -> ICACHE_SYNC_CTRL {
        unsafe { <ICACHE_SYNC_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_addr(self) -> ICACHE_SYNC_ADDR {
        unsafe { <ICACHE_SYNC_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_size(self) -> ICACHE_SYNC_SIZE {
        unsafe { <ICACHE_SYNC_SIZE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x54 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_to_flash_start_vaddr(self) -> IBUS_TO_FLASH_START_VADDR {
        unsafe { <IBUS_TO_FLASH_START_VADDR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_to_flash_end_vaddr(self) -> IBUS_TO_FLASH_END_VADDR {
        unsafe { <IBUS_TO_FLASH_END_VADDR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_to_flash_start_vaddr(self) -> DBUS_TO_FLASH_START_VADDR {
        unsafe { <DBUS_TO_FLASH_START_VADDR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_to_flash_end_vaddr(self) -> DBUS_TO_FLASH_END_VADDR {
        unsafe { <DBUS_TO_FLASH_END_VADDR>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_acs_cnt_clr(self) -> CACHE_ACS_CNT_CLR {
        unsafe { <CACHE_ACS_CNT_CLR>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x78 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_ena(self) -> CACHE_ILG_INT_ENA {
        unsafe { <CACHE_ILG_INT_ENA>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_clr(self) -> CACHE_ILG_INT_CLR {
        unsafe { <CACHE_ILG_INT_CLR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_st(self) -> CACHE_ILG_INT_ST {
        unsafe { <CACHE_ILG_INT_ST>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_ena(self) -> CORE0_ACS_CACHE_INT_ENA {
        unsafe { <CORE0_ACS_CACHE_INT_ENA>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_clr(self) -> CORE0_ACS_CACHE_INT_CLR {
        unsafe { <CORE0_ACS_CACHE_INT_CLR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_st(self) -> CORE0_ACS_CACHE_INT_ST {
        unsafe { <CORE0_ACS_CACHE_INT_ST>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_dbus_reject_st(self) -> CORE0_DBUS_REJECT_ST {
        unsafe { <CORE0_DBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_dbus_reject_vaddr(self) -> CORE0_DBUS_REJECT_VADDR {
        unsafe { <CORE0_DBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_ibus_reject_st(self) -> CORE0_IBUS_REJECT_ST {
        unsafe { <CORE0_IBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_ibus_reject_vaddr(self) -> CORE0_IBUS_REJECT_VADDR {
        unsafe { <CORE0_IBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_fault_content(self) -> CACHE_MMU_FAULT_CONTENT {
        unsafe { <CACHE_MMU_FAULT_CONTENT>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_fault_vaddr(self) -> CACHE_MMU_FAULT_VADDR {
        unsafe { <CACHE_MMU_FAULT_VADDR>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_wrap_around_ctrl(self) -> CACHE_WRAP_AROUND_CTRL {
        unsafe { <CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_power_ctrl(self) -> CACHE_MMU_POWER_CTRL {
        unsafe { <CACHE_MMU_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_state(self) -> CACHE_STATE {
        unsafe { <CACHE_STATE>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_record_disable(
        self,
    ) -> CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE {
        unsafe {
            <CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE>::from_ptr(self.ptr.wrapping_add(180).cast())
        }
    }
    #[doc = "0xb8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_clk_force_on(self) -> CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON {
        unsafe { <CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_preload_int_ctrl(self) -> CACHE_PRELOAD_INT_CTRL {
        unsafe { <CACHE_PRELOAD_INT_CTRL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_sync_int_ctrl(self) -> CACHE_SYNC_INT_CTRL {
        unsafe { <CACHE_SYNC_INT_CTRL>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_owner(self) -> CACHE_MMU_OWNER {
        unsafe { <CACHE_MMU_OWNER>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_conf_misc(self) -> CACHE_CONF_MISC {
        unsafe { <CACHE_CONF_MISC>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_freeze(self) -> ICACHE_FREEZE {
        unsafe { <ICACHE_FREEZE>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_atomic_operate_ena(self) -> ICACHE_ATOMIC_OPERATE_ENA {
        unsafe { <ICACHE_ATOMIC_OPERATE_ENA>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_request(self) -> CACHE_REQUEST {
        unsafe { <CACHE_REQUEST>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0x100 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x3fc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn reg_date(self) -> REG_DATE {
        unsafe { <REG_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](icache_ctrl::R), [`W`](icache_ctrl::W)."]
pub type ICACHE_CTRL = crate::Reg<icache_ctrl::ICACHE_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x03`. Fields: [`R`](icache_ctrl1::R), [`W`](icache_ctrl1::W)."]
pub type ICACHE_CTRL1 = crate::Reg<icache_ctrl1::ICACHE_CTRL1_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_ctrl1;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x05`. Fields: [`R`](icache_tag_power_ctrl::R), [`W`](icache_tag_power_ctrl::W)."]
pub type ICACHE_TAG_POWER_CTRL = crate::Reg<icache_tag_power_ctrl::ICACHE_TAG_POWER_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_tag_power_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x01`. Fields: [`R`](icache_sync_ctrl::R), [`W`](icache_sync_ctrl::W)."]
pub type ICACHE_SYNC_CTRL = crate::Reg<icache_sync_ctrl::ICACHE_SYNC_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](icache_sync_addr::R), [`W`](icache_sync_addr::W)."]
pub type ICACHE_SYNC_ADDR = crate::Reg<icache_sync_addr::ICACHE_SYNC_ADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_addr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](icache_sync_size::R), [`W`](icache_sync_size::W)."]
pub type ICACHE_SYNC_SIZE = crate::Reg<icache_sync_size::ICACHE_SYNC_SIZE_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_size;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x4200_0000`. Fields: [`R`](ibus_to_flash_start_vaddr::R), [`W`](ibus_to_flash_start_vaddr::W)."]
pub type IBUS_TO_FLASH_START_VADDR =
    crate::Reg<ibus_to_flash_start_vaddr::IBUS_TO_FLASH_START_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_to_flash_start_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x423f_ffff`. Fields: [`R`](ibus_to_flash_end_vaddr::R), [`W`](ibus_to_flash_end_vaddr::W)."]
pub type IBUS_TO_FLASH_END_VADDR =
    crate::Reg<ibus_to_flash_end_vaddr::IBUS_TO_FLASH_END_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_to_flash_end_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x3c00_0000`. Fields: [`R`](dbus_to_flash_start_vaddr::R), [`W`](dbus_to_flash_start_vaddr::W)."]
pub type DBUS_TO_FLASH_START_VADDR =
    crate::Reg<dbus_to_flash_start_vaddr::DBUS_TO_FLASH_START_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_to_flash_start_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x3c3f_ffff`. Fields: [`R`](dbus_to_flash_end_vaddr::R), [`W`](dbus_to_flash_end_vaddr::W)."]
pub type DBUS_TO_FLASH_END_VADDR =
    crate::Reg<dbus_to_flash_end_vaddr::DBUS_TO_FLASH_END_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_to_flash_end_vaddr;
#[doc = "This description will be updated in the near future.\n\nWrite-only, reset value `0`. Fields: [`W`](cache_acs_cnt_clr::W)."]
pub type CACHE_ACS_CNT_CLR = crate::Reg<cache_acs_cnt_clr::CACHE_ACS_CNT_CLR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_acs_cnt_clr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_ilg_int_ena::R), [`W`](cache_ilg_int_ena::W)."]
pub type CACHE_ILG_INT_ENA = crate::Reg<cache_ilg_int_ena::CACHE_ILG_INT_ENA_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_ena;
#[doc = "This description will be updated in the near future.\n\nWrite-only, reset value `0`. Fields: [`W`](cache_ilg_int_clr::W)."]
pub type CACHE_ILG_INT_CLR = crate::Reg<cache_ilg_int_clr::CACHE_ILG_INT_CLR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_clr;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](cache_ilg_int_st::R)."]
pub type CACHE_ILG_INT_ST = crate::Reg<cache_ilg_int_st::CACHE_ILG_INT_ST_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_st;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](core0_acs_cache_int_ena::R), [`W`](core0_acs_cache_int_ena::W)."]
pub type CORE0_ACS_CACHE_INT_ENA =
    crate::Reg<core0_acs_cache_int_ena::CORE0_ACS_CACHE_INT_ENA_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_ena;
#[doc = "This description will be updated in the near future.\n\nWrite-only, reset value `0`. Fields: [`W`](core0_acs_cache_int_clr::W)."]
pub type CORE0_ACS_CACHE_INT_CLR =
    crate::Reg<core0_acs_cache_int_clr::CORE0_ACS_CACHE_INT_CLR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_clr;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](core0_acs_cache_int_st::R)."]
pub type CORE0_ACS_CACHE_INT_ST = crate::Reg<core0_acs_cache_int_st::CORE0_ACS_CACHE_INT_ST_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_st;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](core0_dbus_reject_st::R)."]
pub type CORE0_DBUS_REJECT_ST = crate::Reg<core0_dbus_reject_st::CORE0_DBUS_REJECT_ST_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_dbus_reject_st;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core0_dbus_reject_vaddr::R)."]
pub type CORE0_DBUS_REJECT_VADDR =
    crate::Reg<core0_dbus_reject_vaddr::CORE0_DBUS_REJECT_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_dbus_reject_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](core0_ibus_reject_st::R)."]
pub type CORE0_IBUS_REJECT_ST = crate::Reg<core0_ibus_reject_st::CORE0_IBUS_REJECT_ST_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_ibus_reject_st;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core0_ibus_reject_vaddr::R)."]
pub type CORE0_IBUS_REJECT_VADDR =
    crate::Reg<core0_ibus_reject_vaddr::CORE0_IBUS_REJECT_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod core0_ibus_reject_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](cache_mmu_fault_content::R)."]
pub type CACHE_MMU_FAULT_CONTENT =
    crate::Reg<cache_mmu_fault_content::CACHE_MMU_FAULT_CONTENT_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_fault_content;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0`. Fields: [`R`](cache_mmu_fault_vaddr::R)."]
pub type CACHE_MMU_FAULT_VADDR = crate::Reg<cache_mmu_fault_vaddr::CACHE_MMU_FAULT_VADDR_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_fault_vaddr;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_wrap_around_ctrl::R), [`W`](cache_wrap_around_ctrl::W)."]
pub type CACHE_WRAP_AROUND_CTRL = crate::Reg<cache_wrap_around_ctrl::CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_wrap_around_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x05`. Fields: [`R`](cache_mmu_power_ctrl::R), [`W`](cache_mmu_power_ctrl::W)."]
pub type CACHE_MMU_POWER_CTRL = crate::Reg<cache_mmu_power_ctrl::CACHE_MMU_POWER_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_power_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-only, reset value `0x01`. Fields: [`R`](cache_state::R)."]
pub type CACHE_STATE = crate::Reg<cache_state::CACHE_STATE_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_state;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_encrypt_decrypt_record_disable::R), [`W`](cache_encrypt_decrypt_record_disable::W)."]
pub type CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE =
    crate::Reg<cache_encrypt_decrypt_record_disable::CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_encrypt_decrypt_record_disable;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_encrypt_decrypt_clk_force_on::R), [`W`](cache_encrypt_decrypt_clk_force_on::W)."]
pub type CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON =
    crate::Reg<cache_encrypt_decrypt_clk_force_on::CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_encrypt_decrypt_clk_force_on;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_preload_int_ctrl::R), [`W`](cache_preload_int_ctrl::W)."]
pub type CACHE_PRELOAD_INT_CTRL = crate::Reg<cache_preload_int_ctrl::CACHE_PRELOAD_INT_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_preload_int_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_int_ctrl::R), [`W`](cache_sync_int_ctrl::W)."]
pub type CACHE_SYNC_INT_CTRL = crate::Reg<cache_sync_int_ctrl::CACHE_SYNC_INT_CTRL_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_sync_int_ctrl;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_mmu_owner::R), [`W`](cache_mmu_owner::W)."]
pub type CACHE_MMU_OWNER = crate::Reg<cache_mmu_owner::CACHE_MMU_OWNER_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_owner;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_conf_misc::R), [`W`](cache_conf_misc::W)."]
pub type CACHE_CONF_MISC = crate::Reg<cache_conf_misc::CACHE_CONF_MISC_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_conf_misc;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](icache_freeze::R), [`W`](icache_freeze::W)."]
pub type ICACHE_FREEZE = crate::Reg<icache_freeze::ICACHE_FREEZE_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_freeze;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x01`. Fields: [`R`](icache_atomic_operate_ena::R), [`W`](icache_atomic_operate_ena::W)."]
pub type ICACHE_ATOMIC_OPERATE_ENA =
    crate::Reg<icache_atomic_operate_ena::ICACHE_ATOMIC_OPERATE_ENA_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod icache_atomic_operate_ena;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0`. Fields: [`R`](cache_request::R), [`W`](cache_request::W)."]
pub type CACHE_REQUEST = crate::Reg<cache_request::CACHE_REQUEST_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod cache_request;
#[doc = "This description will be updated in the near future.\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "This description will be updated in the near future."]
pub mod clock_gate;
pub use crate::apb_ctrl::{date as reg_date, DATE as REG_DATE};

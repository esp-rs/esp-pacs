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
    #[doc = "0x00 - register description"]
    #[inline(always)]
    pub const fn rom_table_lock(self) -> ROM_TABLE_LOCK {
        unsafe { <ROM_TABLE_LOCK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - register description"]
    #[inline(always)]
    pub const fn rom_table(self) -> ROM_TABLE {
        unsafe { <ROM_TABLE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - register description"]
    #[inline(always)]
    pub const fn apb_peripheral_access_0(self) -> APB_PERIPHERAL_ACCESS_0 {
        unsafe { <APB_PERIPHERAL_ACCESS_0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - register description"]
    #[inline(always)]
    pub const fn apb_peripheral_access_1(self) -> APB_PERIPHERAL_ACCESS_1 {
        unsafe { <APB_PERIPHERAL_ACCESS_1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - register description"]
    #[inline(always)]
    pub const fn internal_sram_usage_0(self) -> INTERNAL_SRAM_USAGE_0 {
        unsafe { <INTERNAL_SRAM_USAGE_0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - register description"]
    #[inline(always)]
    pub const fn internal_sram_usage_1(self) -> INTERNAL_SRAM_USAGE_1 {
        unsafe { <INTERNAL_SRAM_USAGE_1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - register description"]
    #[inline(always)]
    pub const fn internal_sram_usage_3(self) -> INTERNAL_SRAM_USAGE_3 {
        unsafe { <INTERNAL_SRAM_USAGE_3>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - register description"]
    #[inline(always)]
    pub const fn cache_tag_access_0(self) -> CACHE_TAG_ACCESS_0 {
        unsafe { <CACHE_TAG_ACCESS_0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - register description"]
    #[inline(always)]
    pub const fn cache_tag_access_1(self) -> CACHE_TAG_ACCESS_1 {
        unsafe { <CACHE_TAG_ACCESS_1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - register description"]
    #[inline(always)]
    pub const fn cache_mmu_access_0(self) -> CACHE_MMU_ACCESS_0 {
        unsafe { <CACHE_MMU_ACCESS_0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - register description"]
    #[inline(always)]
    pub const fn cache_mmu_access_1(self) -> CACHE_MMU_ACCESS_1 {
        unsafe { <CACHE_MMU_ACCESS_1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - register description"]
    #[inline(always)]
    pub const fn pif_access_monitor_0(self) -> PIF_ACCESS_MONITOR_0 {
        unsafe { <PIF_ACCESS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - register description"]
    #[inline(always)]
    pub const fn pif_access_monitor_1(self) -> PIF_ACCESS_MONITOR_1 {
        unsafe { <PIF_ACCESS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - register description"]
    #[inline(always)]
    pub const fn pif_access_monitor_2(self) -> PIF_ACCESS_MONITOR_2 {
        unsafe { <PIF_ACCESS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - register description"]
    #[inline(always)]
    pub const fn pif_access_monitor_3(self) -> PIF_ACCESS_MONITOR_3 {
        unsafe { <PIF_ACCESS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - register description"]
    #[inline(always)]
    pub const fn xts_aes_key_update(self) -> XTS_AES_KEY_UPDATE {
        unsafe { <XTS_AES_KEY_UPDATE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0xffc - register description"]
    #[inline(always)]
    pub const fn sensitive_reg_date(self) -> SENSITIVE_REG_DATE {
        unsafe { <SENSITIVE_REG_DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](rom_table_lock::R), [`W`](rom_table_lock::W)."]
pub type ROM_TABLE_LOCK = crate::Reg<rom_table_lock::ROM_TABLE_LOCK_SPEC>;
#[doc = "register description"]
pub mod rom_table_lock;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](rom_table::R), [`W`](rom_table::W)."]
pub type ROM_TABLE = crate::Reg<rom_table::ROM_TABLE_SPEC>;
#[doc = "register description"]
pub mod rom_table;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](apb_peripheral_access_0::R), [`W`](apb_peripheral_access_0::W)."]
pub type APB_PERIPHERAL_ACCESS_0 =
    crate::Reg<apb_peripheral_access_0::APB_PERIPHERAL_ACCESS_0_SPEC>;
#[doc = "register description"]
pub mod apb_peripheral_access_0;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](apb_peripheral_access_1::R), [`W`](apb_peripheral_access_1::W)."]
pub type APB_PERIPHERAL_ACCESS_1 =
    crate::Reg<apb_peripheral_access_1::APB_PERIPHERAL_ACCESS_1_SPEC>;
#[doc = "register description"]
pub mod apb_peripheral_access_1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_0::R), [`W`](internal_sram_usage_0::W)."]
pub type INTERNAL_SRAM_USAGE_0 = crate::Reg<internal_sram_usage_0::INTERNAL_SRAM_USAGE_0_SPEC>;
#[doc = "register description"]
pub mod internal_sram_usage_0;
#[doc = "register description\n\nRead-write, reset value `0x0f`. Fields: [`R`](internal_sram_usage_1::R), [`W`](internal_sram_usage_1::W)."]
pub type INTERNAL_SRAM_USAGE_1 = crate::Reg<internal_sram_usage_1::INTERNAL_SRAM_USAGE_1_SPEC>;
#[doc = "register description"]
pub mod internal_sram_usage_1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_3::R), [`W`](internal_sram_usage_3::W)."]
pub type INTERNAL_SRAM_USAGE_3 = crate::Reg<internal_sram_usage_3::INTERNAL_SRAM_USAGE_3_SPEC>;
#[doc = "register description"]
pub mod internal_sram_usage_3;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_access_0::R), [`W`](cache_tag_access_0::W)."]
pub type CACHE_TAG_ACCESS_0 = crate::Reg<cache_tag_access_0::CACHE_TAG_ACCESS_0_SPEC>;
#[doc = "register description"]
pub mod cache_tag_access_0;
#[doc = "register description\n\nRead-write, reset value `0x0f`. Fields: [`R`](cache_tag_access_1::R), [`W`](cache_tag_access_1::W)."]
pub type CACHE_TAG_ACCESS_1 = crate::Reg<cache_tag_access_1::CACHE_TAG_ACCESS_1_SPEC>;
#[doc = "register description"]
pub mod cache_tag_access_1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_mmu_access_0::R), [`W`](cache_mmu_access_0::W)."]
pub type CACHE_MMU_ACCESS_0 = crate::Reg<cache_mmu_access_0::CACHE_MMU_ACCESS_0_SPEC>;
#[doc = "register description"]
pub mod cache_mmu_access_0;
#[doc = "register description\n\nRead-write, reset value `0x03`. Fields: [`R`](cache_mmu_access_1::R), [`W`](cache_mmu_access_1::W)."]
pub type CACHE_MMU_ACCESS_1 = crate::Reg<cache_mmu_access_1::CACHE_MMU_ACCESS_1_SPEC>;
#[doc = "register description"]
pub mod cache_mmu_access_1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pif_access_monitor_0::R), [`W`](pif_access_monitor_0::W)."]
pub type PIF_ACCESS_MONITOR_0 = crate::Reg<pif_access_monitor_0::PIF_ACCESS_MONITOR_0_SPEC>;
#[doc = "register description"]
pub mod pif_access_monitor_0;
#[doc = "register description\n\nRead-write, reset value `0x03`. Fields: [`R`](pif_access_monitor_1::R), [`W`](pif_access_monitor_1::W)."]
pub type PIF_ACCESS_MONITOR_1 = crate::Reg<pif_access_monitor_1::PIF_ACCESS_MONITOR_1_SPEC>;
#[doc = "register description"]
pub mod pif_access_monitor_1;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pif_access_monitor_2::R)."]
pub type PIF_ACCESS_MONITOR_2 = crate::Reg<pif_access_monitor_2::PIF_ACCESS_MONITOR_2_SPEC>;
#[doc = "register description"]
pub mod pif_access_monitor_2;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pif_access_monitor_3::R)."]
pub type PIF_ACCESS_MONITOR_3 = crate::Reg<pif_access_monitor_3::PIF_ACCESS_MONITOR_3_SPEC>;
#[doc = "register description"]
pub mod pif_access_monitor_3;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](xts_aes_key_update::R), [`W`](xts_aes_key_update::W)."]
pub type XTS_AES_KEY_UPDATE = crate::Reg<xts_aes_key_update::XTS_AES_KEY_UPDATE_SPEC>;
#[doc = "register description"]
pub mod xts_aes_key_update;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
pub use crate::apb_ctrl::{date as sensitive_reg_date, DATE as SENSITIVE_REG_DATE};

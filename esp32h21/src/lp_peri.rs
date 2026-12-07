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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn reset_en(self) -> RESET_EN {
        unsafe { <RESET_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn rng_cfg(self) -> RNG_CFG {
        unsafe { <RNG_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn cpu(self) -> CPU {
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn bus_timeout(self) -> BUS_TIMEOUT {
        unsafe { <BUS_TIMEOUT>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn bus_timeout_addr(self) -> BUS_TIMEOUT_ADDR {
        unsafe { <BUS_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn bus_timeout_uid(self) -> BUS_TIMEOUT_UID {
        unsafe { <BUS_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn mem_ctrl(self) -> MEM_CTRL {
        unsafe { <MEM_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn interrupt_source(self) -> INTERRUPT_SOURCE {
        unsafe { <INTERRUPT_SOURCE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need des"]
    #[inline(always)]
    pub const fn debug_sel0(self) -> DEBUG_SEL0 {
        unsafe { <DEBUG_SEL0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need des"]
    #[inline(always)]
    pub const fn debug_sel1(self) -> DEBUG_SEL1 {
        unsafe { <DEBUG_SEL1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - rng result sync register"]
    #[inline(always)]
    pub const fn rng_data(self) -> RNG_DATA {
        unsafe { <RNG_DATA>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x7f00_0000`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "need_des"]
pub mod clk_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](reset_en::R), [`W`](reset_en::W)."]
pub type RESET_EN = crate::Reg<reset_en::RESET_EN_SPEC>;
#[doc = "need_des"]
pub mod reset_en;
#[doc = "need_des\n\nRead-write, reset value `0x0ffe`. Fields: [`R`](rng_cfg::R), [`W`](rng_cfg::W)."]
pub type RNG_CFG = crate::Reg<rng_cfg::RNG_CFG_SPEC>;
#[doc = "need_des"]
pub mod rng_cfg;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](cpu::R), [`W`](cpu::W)."]
pub type CPU = crate::Reg<cpu::CPU_SPEC>;
#[doc = "need_des"]
pub mod cpu;
#[doc = "need_des\n\nRead-write, reset value `0xbfff_c000`. Fields: [`R`](bus_timeout::R), [`W`](bus_timeout::W)."]
pub type BUS_TIMEOUT = crate::Reg<bus_timeout::BUS_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod bus_timeout;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](bus_timeout_addr::R)."]
pub type BUS_TIMEOUT_ADDR = crate::Reg<bus_timeout_addr::BUS_TIMEOUT_ADDR_SPEC>;
#[doc = "need_des"]
pub mod bus_timeout_addr;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](bus_timeout_uid::R)."]
pub type BUS_TIMEOUT_UID = crate::Reg<bus_timeout_uid::BUS_TIMEOUT_UID_SPEC>;
#[doc = "need_des"]
pub mod bus_timeout_uid;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](mem_ctrl::R), [`W`](mem_ctrl::W)."]
pub type MEM_CTRL = crate::Reg<mem_ctrl::MEM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod mem_ctrl;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](interrupt_source::R)."]
pub type INTERRUPT_SOURCE = crate::Reg<interrupt_source::INTERRUPT_SOURCE_SPEC>;
#[doc = "need_des"]
pub mod interrupt_source;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel0::R), [`W`](debug_sel0::W)."]
pub type DEBUG_SEL0 = crate::Reg<debug_sel0::DEBUG_SEL0_SPEC>;
#[doc = "need des"]
pub mod debug_sel0;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel1::R), [`W`](debug_sel1::W)."]
pub type DEBUG_SEL1 = crate::Reg<debug_sel1::DEBUG_SEL1_SPEC>;
#[doc = "need des"]
pub mod debug_sel1;
#[doc = "rng result sync register\n\nRead-only, reset value `0`. Fields: [`R`](rng_data::R)."]
pub type RNG_DATA = crate::Reg<rng_data::RNG_DATA_SPEC>;
#[doc = "rng result sync register"]
pub mod rng_data;
pub use crate::dma::{date, DATE};

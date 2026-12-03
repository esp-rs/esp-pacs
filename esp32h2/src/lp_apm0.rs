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
    #[doc = "0x00 - Region filter enable register"]
    #[inline(always)]
    pub const fn region_filter_en(self) -> REGION_FILTER_EN {
        unsafe { <REGION_FILTER_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Region address register"]
    #[inline(always)]
    pub const fn region0_addr_start(self) -> REGION0_ADDR_START {
        unsafe { <REGION0_ADDR_START>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Region address register"]
    #[inline(always)]
    pub const fn region0_addr_end(self) -> REGION0_ADDR_END {
        unsafe { <REGION0_ADDR_END>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region0_pms_attr(self) -> REGION0_PMS_ATTR {
        unsafe { <REGION0_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Region address register"]
    #[inline(always)]
    pub const fn region1_addr_start(self) -> REGION1_ADDR_START {
        unsafe { <REGION1_ADDR_START>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Region address register"]
    #[inline(always)]
    pub const fn region1_addr_end(self) -> REGION1_ADDR_END {
        unsafe { <REGION1_ADDR_END>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region1_pms_attr(self) -> REGION1_PMS_ATTR {
        unsafe { <REGION1_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Region address register"]
    #[inline(always)]
    pub const fn region2_addr_start(self) -> REGION2_ADDR_START {
        unsafe { <REGION2_ADDR_START>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Region address register"]
    #[inline(always)]
    pub const fn region2_addr_end(self) -> REGION2_ADDR_END {
        unsafe { <REGION2_ADDR_END>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region2_pms_attr(self) -> REGION2_PMS_ATTR {
        unsafe { <REGION2_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Region address register"]
    #[inline(always)]
    pub const fn region3_addr_start(self) -> REGION3_ADDR_START {
        unsafe { <REGION3_ADDR_START>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Region address register"]
    #[inline(always)]
    pub const fn region3_addr_end(self) -> REGION3_ADDR_END {
        unsafe { <REGION3_ADDR_END>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region3_pms_attr(self) -> REGION3_PMS_ATTR {
        unsafe { <REGION3_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0xc4 - PMS function control register"]
    #[inline(always)]
    pub const fn func_ctrl(self) -> FUNC_CTRL {
        unsafe { <FUNC_CTRL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - M0 status register"]
    #[inline(always)]
    pub const fn m0_status(self) -> M0_STATUS {
        unsafe { <M0_STATUS>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - M0 status clear register"]
    #[inline(always)]
    pub const fn m0_status_clr(self) -> M0_STATUS_CLR {
        unsafe { <M0_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - M0 exception_info0 register"]
    #[inline(always)]
    pub const fn m0_exception_info0(self) -> M0_EXCEPTION_INFO0 {
        unsafe { <M0_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - M0 exception_info1 register"]
    #[inline(always)]
    pub const fn m0_exception_info1(self) -> M0_EXCEPTION_INFO1 {
        unsafe { <M0_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0x7fc - Version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Region filter enable register\n\nRead-write, reset value `0x01`. Fields: [`R`](region_filter_en::R), [`W`](region_filter_en::W)."]
pub type REGION_FILTER_EN = crate::Reg<region_filter_en::REGION_FILTER_EN_SPEC>;
#[doc = "Region filter enable register"]
pub mod region_filter_en;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region0_addr_start::R), [`W`](region0_addr_start::W)."]
pub type REGION0_ADDR_START = crate::Reg<region0_addr_start::REGION0_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region0_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region0_addr_end::R), [`W`](region0_addr_end::W)."]
pub type REGION0_ADDR_END = crate::Reg<region0_addr_end::REGION0_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region0_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0`. Fields: [`R`](region0_pms_attr::R), [`W`](region0_pms_attr::W)."]
pub type REGION0_PMS_ATTR = crate::Reg<region0_pms_attr::REGION0_PMS_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region0_pms_attr;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region1_addr_start::R), [`W`](region1_addr_start::W)."]
pub type REGION1_ADDR_START = crate::Reg<region1_addr_start::REGION1_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region1_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region1_addr_end::R), [`W`](region1_addr_end::W)."]
pub type REGION1_ADDR_END = crate::Reg<region1_addr_end::REGION1_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region1_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0`. Fields: [`R`](region1_pms_attr::R), [`W`](region1_pms_attr::W)."]
pub type REGION1_PMS_ATTR = crate::Reg<region1_pms_attr::REGION1_PMS_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region1_pms_attr;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region2_addr_start::R), [`W`](region2_addr_start::W)."]
pub type REGION2_ADDR_START = crate::Reg<region2_addr_start::REGION2_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region2_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region2_addr_end::R), [`W`](region2_addr_end::W)."]
pub type REGION2_ADDR_END = crate::Reg<region2_addr_end::REGION2_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region2_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0`. Fields: [`R`](region2_pms_attr::R), [`W`](region2_pms_attr::W)."]
pub type REGION2_PMS_ATTR = crate::Reg<region2_pms_attr::REGION2_PMS_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region2_pms_attr;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region3_addr_start::R), [`W`](region3_addr_start::W)."]
pub type REGION3_ADDR_START = crate::Reg<region3_addr_start::REGION3_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region3_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region3_addr_end::R), [`W`](region3_addr_end::W)."]
pub type REGION3_ADDR_END = crate::Reg<region3_addr_end::REGION3_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region3_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0`. Fields: [`R`](region3_pms_attr::R), [`W`](region3_pms_attr::W)."]
pub type REGION3_PMS_ATTR = crate::Reg<region3_pms_attr::REGION3_PMS_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region3_pms_attr;
#[doc = "PMS function control register\n\nRead-write, reset value `0x01`. Fields: [`R`](func_ctrl::R), [`W`](func_ctrl::W)."]
pub type FUNC_CTRL = crate::Reg<func_ctrl::FUNC_CTRL_SPEC>;
#[doc = "PMS function control register"]
pub mod func_ctrl;
#[doc = "M0 status register\n\nRead-only, reset value `0`. Fields: [`R`](m0_status::R)."]
pub type M0_STATUS = crate::Reg<m0_status::M0_STATUS_SPEC>;
#[doc = "M0 status register"]
pub mod m0_status;
#[doc = "M0 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m0_status_clr::W)."]
pub type M0_STATUS_CLR = crate::Reg<m0_status_clr::M0_STATUS_CLR_SPEC>;
#[doc = "M0 status clear register"]
pub mod m0_status_clr;
#[doc = "M0 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m0_exception_info0::R)."]
pub type M0_EXCEPTION_INFO0 = crate::Reg<m0_exception_info0::M0_EXCEPTION_INFO0_SPEC>;
#[doc = "M0 exception_info0 register"]
pub mod m0_exception_info0;
#[doc = "M0 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m0_exception_info1::R)."]
pub type M0_EXCEPTION_INFO1 = crate::Reg<m0_exception_info1::M0_EXCEPTION_INFO1_SPEC>;
#[doc = "M0 exception_info1 register"]
pub mod m0_exception_info1;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gating register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};

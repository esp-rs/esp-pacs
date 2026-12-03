#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
pub struct CPU {
    ptr: *mut u8,
}
unsafe impl Send for CPU {}
unsafe impl crate::FromPtr for CPU {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CPU {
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
    #[doc = "0x00 - core0 monitor enable configuration register"]
    #[inline(always)]
    pub const fn montr_ena(self) -> MONTR_ENA {
        unsafe { <MONTR_ENA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - core0 monitor interrupt status register"]
    #[inline(always)]
    pub const fn intr_raw(self) -> INTR_RAW {
        unsafe { <INTR_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - core0 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn intr_ena(self) -> INTR_ENA {
        unsafe { <INTR_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - core0 monitor interrupt clr register"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - stack min value"]
    #[inline(always)]
    pub const fn sp_min(self) -> SP_MIN {
        unsafe { <SP_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - stack max value"]
    #[inline(always)]
    pub const fn sp_max(self) -> SP_MAX {
        unsafe { <SP_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - stack monitor pc status register"]
    #[inline(always)]
    pub const fn sp_pc(self) -> SP_PC {
        unsafe { <SP_PC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - record enable configuration register"]
    #[inline(always)]
    pub const fn rcd_en(self) -> RCD_EN {
        unsafe { <RCD_EN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - record status regsiter"]
    #[inline(always)]
    pub const fn rcd_pdebugpc(self) -> RCD_PDEBUGPC {
        unsafe { <RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - record status regsiter"]
    #[inline(always)]
    pub const fn rcd_pdebugsp(self) -> RCD_PDEBUGSP {
        unsafe { <RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - cpu status register"]
    #[inline(always)]
    pub const fn lastpc_before_exception(self) -> LASTPC_BEFORE_EXCEPTION {
        unsafe { <LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - cpu status register"]
    #[inline(always)]
    pub const fn debug_mode(self) -> DEBUG_MODE {
        unsafe { <DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
}
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](debug_mode::R)."]
pub type DEBUG_MODE = crate::Reg<debug_mode::DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod debug_mode;
#[doc = "core0 monitor interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "core0 monitor interrupt clr register"]
pub mod intr_clr;
#[doc = "core0 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](intr_ena::R), [`W`](intr_ena::W)."]
pub type INTR_ENA = crate::Reg<intr_ena::INTR_ENA_SPEC>;
#[doc = "core0 monitor interrupt enable register"]
pub mod intr_ena;
#[doc = "core0 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "core0 monitor interrupt status register"]
pub mod intr_raw;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](lastpc_before_exception::R)."]
pub type LASTPC_BEFORE_EXCEPTION =
    crate::Reg<lastpc_before_exception::LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod lastpc_before_exception;
#[doc = "core0 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](montr_ena::R), [`W`](montr_ena::W)."]
pub type MONTR_ENA = crate::Reg<montr_ena::MONTR_ENA_SPEC>;
#[doc = "core0 monitor enable configuration register"]
pub mod montr_ena;
#[doc = "record enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rcd_en::R), [`W`](rcd_en::W)."]
pub type RCD_EN = crate::Reg<rcd_en::RCD_EN_SPEC>;
#[doc = "record enable configuration register"]
pub mod rcd_en;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugpc::R)."]
pub type RCD_PDEBUGPC = crate::Reg<rcd_pdebugpc::RCD_PDEBUGPC_SPEC>;
#[doc = "record status regsiter"]
pub mod rcd_pdebugpc;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugsp::R)."]
pub type RCD_PDEBUGSP = crate::Reg<rcd_pdebugsp::RCD_PDEBUGSP_SPEC>;
#[doc = "record status regsiter"]
pub mod rcd_pdebugsp;
#[doc = "stack max value\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sp_max::R), [`W`](sp_max::W)."]
pub type SP_MAX = crate::Reg<sp_max::SP_MAX_SPEC>;
#[doc = "stack max value"]
pub mod sp_max;
#[doc = "stack min value\n\nRead-write, reset value `0`. Fields: [`R`](sp_min::R), [`W`](sp_min::W)."]
pub type SP_MIN = crate::Reg<sp_min::SP_MIN_SPEC>;
#[doc = "stack min value"]
pub mod sp_min;
#[doc = "stack monitor pc status register\n\nRead-only, reset value `0`. Fields: [`R`](sp_pc::R)."]
pub type SP_PC = crate::Reg<sp_pc::SP_PC_SPEC>;
#[doc = "stack monitor pc status register"]
pub mod sp_pc;

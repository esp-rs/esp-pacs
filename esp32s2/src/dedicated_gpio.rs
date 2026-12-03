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
    #[doc = "0x00 - Dedicated GPIO directive output register"]
    #[inline(always)]
    pub const fn out_drt(self) -> OUT_DRT {
        unsafe { <OUT_DRT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Dedicated GPIO mask output register"]
    #[inline(always)]
    pub const fn out_msk(self) -> OUT_MSK {
        unsafe { <OUT_MSK>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Dedicated GPIO individual output register"]
    #[inline(always)]
    pub const fn out_idv(self) -> OUT_IDV {
        unsafe { <OUT_IDV>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Dedicated GPIO output status register"]
    #[inline(always)]
    pub const fn out_scan(self) -> OUT_SCAN {
        unsafe { <OUT_SCAN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Dedicated GPIO output mode selection register"]
    #[inline(always)]
    pub const fn out_cpu(self) -> OUT_CPU {
        unsafe { <OUT_CPU>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Dedicated GPIO input delay configuration register"]
    #[inline(always)]
    pub const fn in_dly(self) -> IN_DLY {
        unsafe { <IN_DLY>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Dedicated GPIO input status register"]
    #[inline(always)]
    pub const fn in_scan(self) -> IN_SCAN {
        unsafe { <IN_SCAN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Dedicated GPIO interrupts generation mode register"]
    #[inline(always)]
    pub const fn intr_rcgn(self) -> INTR_RCGN {
        unsafe { <INTR_RCGN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Raw interrupt status"]
    #[inline(always)]
    pub const fn intr_raw(self) -> INTR_RAW {
        unsafe { <INTR_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn intr_rls(self) -> INTR_RLS {
        unsafe { <INTR_RLS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Masked interrupt status"]
    #[inline(always)]
    pub const fn intr_st(self) -> INTR_ST {
        unsafe { <INTR_ST>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Interrupt clear bits"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
}
#[doc = "Dedicated GPIO directive output register\n\nWrite-only, reset value `0`. Fields: [`W`](out_drt::W)."]
pub type OUT_DRT = crate::Reg<out_drt::OUT_DRT_SPEC>;
#[doc = "Dedicated GPIO directive output register"]
pub mod out_drt;
#[doc = "Dedicated GPIO mask output register\n\nWrite-only, reset value `0`. Fields: [`W`](out_msk::W)."]
pub type OUT_MSK = crate::Reg<out_msk::OUT_MSK_SPEC>;
#[doc = "Dedicated GPIO mask output register"]
pub mod out_msk;
#[doc = "Dedicated GPIO individual output register\n\nWrite-only, reset value `0`. Fields: [`W`](out_idv::W)."]
pub type OUT_IDV = crate::Reg<out_idv::OUT_IDV_SPEC>;
#[doc = "Dedicated GPIO individual output register"]
pub mod out_idv;
#[doc = "Dedicated GPIO output status register\n\nRead-only, reset value `0`. Fields: [`R`](out_scan::R)."]
pub type OUT_SCAN = crate::Reg<out_scan::OUT_SCAN_SPEC>;
#[doc = "Dedicated GPIO output status register"]
pub mod out_scan;
#[doc = "Dedicated GPIO output mode selection register\n\nRead-write, reset value `0`. Fields: [`R`](out_cpu::R), [`W`](out_cpu::W)."]
pub type OUT_CPU = crate::Reg<out_cpu::OUT_CPU_SPEC>;
#[doc = "Dedicated GPIO output mode selection register"]
pub mod out_cpu;
#[doc = "Dedicated GPIO input delay configuration register\n\nRead-write, reset value `0`. Fields: [`R`](in_dly::R), [`W`](in_dly::W)."]
pub type IN_DLY = crate::Reg<in_dly::IN_DLY_SPEC>;
#[doc = "Dedicated GPIO input delay configuration register"]
pub mod in_dly;
#[doc = "Dedicated GPIO input status register\n\nRead-only, reset value `0`. Fields: [`R`](in_scan::R)."]
pub type IN_SCAN = crate::Reg<in_scan::IN_SCAN_SPEC>;
#[doc = "Dedicated GPIO input status register"]
pub mod in_scan;
#[doc = "Dedicated GPIO interrupts generation mode register\n\nRead-write, reset value `0`. Fields: [`R`](intr_rcgn::R), [`W`](intr_rcgn::W)."]
pub type INTR_RCGN = crate::Reg<intr_rcgn::INTR_RCGN_SPEC>;
#[doc = "Dedicated GPIO interrupts generation mode register"]
pub mod intr_rcgn;
#[doc = "Raw interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod intr_raw;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](intr_rls::R), [`W`](intr_rls::W)."]
pub type INTR_RLS = crate::Reg<intr_rls::INTR_RLS_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod intr_rls;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](intr_st::R)."]
pub type INTR_ST = crate::Reg<intr_st::INTR_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod intr_st;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod intr_clr;

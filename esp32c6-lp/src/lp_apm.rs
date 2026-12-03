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
    #[doc = "0x04..0x34 - Cluster REGION%s, containing REGION*_ADDR_START, REGION*_ADDR_END, REGION*_PMS_ATTR"]
    #[inline(always)]
    pub const fn region(self, n: usize) -> REGION {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <REGION>::from_ptr(self.ptr.wrapping_add(4 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x34 - Cluster REGION%s, containing REGION*_ADDR_START, REGION*_ADDR_END, REGION*_PMS_ATTR"]
    #[inline(always)]
    pub fn region_iter(self) -> crate::ArrayIter<REGION> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 12, 4) }
    }
    #[doc = "0xc4 - PMS function control register"]
    #[inline(always)]
    pub const fn func_ctrl(self) -> FUNC_CTRL {
        unsafe { <FUNC_CTRL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8..0xe8 - Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
    #[inline(always)]
    pub const fn m(self, n: usize) -> M {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <M>::from_ptr(self.ptr.wrapping_add(200 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc8..0xe8 - Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
    #[inline(always)]
    pub fn m_iter(self) -> crate::ArrayIter<M> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(200), 16, 2) }
    }
    #[doc = "0xe8 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xfc - Version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Region filter enable register\n\nRead-write, reset value `0x01`. Fields: [`R`](region_filter_en::R), [`W`](region_filter_en::W)."]
pub type REGION_FILTER_EN = crate::Reg<region_filter_en::REGION_FILTER_EN_SPEC>;
#[doc = "Region filter enable register"]
pub mod region_filter_en;
#[doc = "Cluster REGION%s, containing REGION*_ADDR_START, REGION*_ADDR_END, REGION*_PMS_ATTR"]
pub use self::region::REGION;
#[doc = r"Cluster"]
#[doc = "Cluster REGION%s, containing REGION*_ADDR_START, REGION*_ADDR_END, REGION*_PMS_ATTR"]
pub mod region;
#[doc = "PMS function control register\n\nRead-write, reset value `0x03`. Fields: [`R`](func_ctrl::R), [`W`](func_ctrl::W)."]
pub type FUNC_CTRL = crate::Reg<func_ctrl::FUNC_CTRL_SPEC>;
#[doc = "PMS function control register"]
pub mod func_ctrl;
#[doc = "Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
pub use self::m::M;
#[doc = r"Cluster"]
#[doc = "Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
pub mod m;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gating register"]
pub mod clock_gate;
#[doc = "Version register\n\nRead-write, reset value `0x0220_5240`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version register"]
pub mod date;

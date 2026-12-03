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
    #[doc = "0x04..0x24 - Region address register"]
    #[inline(always)]
    pub const fn region_addr_start(self, n: usize) -> REGION_ADDR_START {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <REGION_ADDR_START>::from_ptr(self.ptr.wrapping_add(4 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x24 - Region address register"]
    #[inline(always)]
    pub fn region_addr_start_iter(self) -> crate::ArrayIter<REGION_ADDR_START> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 12, 8) }
    }
    #[doc = "0x08..0x28 - Region address register"]
    #[inline(always)]
    pub const fn region_addr_end(self, n: usize) -> REGION_ADDR_END {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <REGION_ADDR_END>::from_ptr(self.ptr.wrapping_add(8 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x28 - Region address register"]
    #[inline(always)]
    pub fn region_addr_end_iter(self) -> crate::ArrayIter<REGION_ADDR_END> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 12, 8) }
    }
    #[doc = "0x0c..0x2c - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region_attr(self, n: usize) -> REGION_ATTR {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <REGION_ATTR>::from_ptr(self.ptr.wrapping_add(12 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x2c - Region access authority attribute register"]
    #[inline(always)]
    pub fn region_attr_iter(self) -> crate::ArrayIter<REGION_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 12, 8) }
    }
    #[doc = "0xbc - APM function control register"]
    #[inline(always)]
    pub const fn func_ctrl(self) -> FUNC_CTRL {
        unsafe { <FUNC_CTRL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0..0x110 - Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
    #[inline(always)]
    pub const fn m(self, n: usize) -> M {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <M>::from_ptr(self.ptr.wrapping_add(192 + n * 20).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0x110 - Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
    #[inline(always)]
    pub fn m_iter(self) -> crate::ArrayIter<M> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(192), 20, 4) }
    }
    #[doc = "0x10c - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x3f8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Region filter enable register\n\nRead-write, reset value `0x01`. Fields: [`R`](region_filter_en::R), [`W`](region_filter_en::W)."]
pub type REGION_FILTER_EN = crate::Reg<region_filter_en::REGION_FILTER_EN_SPEC>;
#[doc = "Region filter enable register"]
pub mod region_filter_en;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region_addr_start::R), [`W`](region_addr_start::W)."]
pub type REGION_ADDR_START = crate::Reg<region_addr_start::REGION_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region_addr_end::R), [`W`](region_addr_end::W)."]
pub type REGION_ADDR_END = crate::Reg<region_addr_end::REGION_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0x7000`. Fields: [`R`](region_attr::R), [`W`](region_attr::W)."]
pub type REGION_ATTR = crate::Reg<region_attr::REGION_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region_attr;
#[doc = "APM function control register\n\nRead-write, reset value `0x0f`. Fields: [`R`](func_ctrl::R), [`W`](func_ctrl::W)."]
pub type FUNC_CTRL = crate::Reg<func_ctrl::FUNC_CTRL_SPEC>;
#[doc = "APM function control register"]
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
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_6260`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;

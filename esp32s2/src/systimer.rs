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
    #[doc = "0x00 - Configure system timer clock"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Load value to system timer"]
    #[inline(always)]
    pub const fn load(self) -> LOAD {
        unsafe { <LOAD>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - High 32 bits to be loaded to system timer"]
    #[inline(always)]
    pub const fn load_hi(self) -> LOAD_HI {
        unsafe { <LOAD_HI>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Low 32 bits to be loaded to system timer"]
    #[inline(always)]
    pub const fn load_lo(self) -> LOAD_LO {
        unsafe { <LOAD_LO>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - System timer accumulation step"]
    #[inline(always)]
    pub const fn step(self) -> STEP {
        unsafe { <STEP>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14..0x2c - Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
    #[inline(always)]
    pub const fn trgt(self, n: usize) -> TRGT {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TRGT>::from_ptr(self.ptr.wrapping_add(20 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14..0x2c - Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
    #[inline(always)]
    pub fn trgt_iter(self) -> crate::ArrayIter<TRGT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(20), 8, 3) }
    }
    #[doc = "0x2c..0x38 - Configure work mode for system timer target %s"]
    #[inline(always)]
    pub const fn target_conf(self, n: usize) -> TARGET_CONF {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TARGET_CONF>::from_ptr(self.ptr.wrapping_add(44 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c..0x38 - Configure work mode for system timer target %s"]
    #[inline(always)]
    pub fn target_conf_iter(self) -> crate::ArrayIter<TARGET_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(44), 4, 3) }
    }
    #[doc = "0x38 - Read out system timer value"]
    #[inline(always)]
    pub const fn unit_op(self, n: usize) -> UNIT_OP {
        #[allow(clippy::no_effect)]
        [(); 1][n];
        unsafe { <UNIT_OP>::from_ptr(self.ptr.wrapping_add(56 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38 - Read out system timer value"]
    #[inline(always)]
    pub fn unit_op_iter(self) -> crate::ArrayIter<UNIT_OP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 4, 1) }
    }
    #[doc = "0x3c..0x44 - Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
    #[inline(always)]
    pub const fn unit_value(self, n: usize) -> UNIT_VALUE {
        #[allow(clippy::no_effect)]
        [(); 1][n];
        unsafe { <UNIT_VALUE>::from_ptr(self.ptr.wrapping_add(60 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3c..0x44 - Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
    #[inline(always)]
    pub fn unit_value_iter(self) -> crate::ArrayIter<UNIT_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(60), 8, 1) }
    }
    #[doc = "0x44 - System timer interrupt enable"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - System timer interrupt raw"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - System timer interrupt clear"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Configure system timer clock\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Configure system timer clock"]
pub mod conf;
#[doc = "Load value to system timer\n\nWrite-only, reset value `0`. Fields: [`W`](load::W)."]
pub type LOAD = crate::Reg<load::LOAD_SPEC>;
#[doc = "Load value to system timer"]
pub mod load;
#[doc = "High 32 bits to be loaded to system timer\n\nRead-write, reset value `0`. Fields: [`R`](load_hi::R), [`W`](load_hi::W)."]
pub type LOAD_HI = crate::Reg<load_hi::LOAD_HI_SPEC>;
#[doc = "High 32 bits to be loaded to system timer"]
pub mod load_hi;
#[doc = "Low 32 bits to be loaded to system timer\n\nRead-write, reset value `0`. Fields: [`R`](load_lo::R), [`W`](load_lo::W)."]
pub type LOAD_LO = crate::Reg<load_lo::LOAD_LO_SPEC>;
#[doc = "Low 32 bits to be loaded to system timer"]
pub mod load_lo;
#[doc = "System timer accumulation step\n\nRead-write, reset value `0x0450`. Fields: [`R`](step::R), [`W`](step::W)."]
pub type STEP = crate::Reg<step::STEP_SPEC>;
#[doc = "System timer accumulation step"]
pub mod step;
#[doc = "Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
pub use self::trgt::TRGT;
#[doc = r"Cluster"]
#[doc = "Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
pub mod trgt;
#[doc = "Configure work mode for system timer target %s\n\nRead-write, reset value `0`. Fields: [`R`](target_conf::R), [`W`](target_conf::W)."]
pub type TARGET_CONF = crate::Reg<target_conf::TARGET_CONF_SPEC>;
#[doc = "Configure work mode for system timer target %s"]
pub mod target_conf;
#[doc = "Read out system timer value\n\nRead-write, reset value `0`. Fields: [`R`](unit_op::R), [`W`](unit_op::W)."]
pub type UNIT_OP = crate::Reg<unit_op::UNIT_OP_SPEC>;
#[doc = "Read out system timer value"]
pub mod unit_op;
#[doc = "Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
pub use self::unit_value::UNIT_VALUE;
#[doc = r"Cluster"]
#[doc = "Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
pub mod unit_value;
#[doc = "System timer interrupt enable\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "System timer interrupt enable"]
pub mod int_ena;
#[doc = "System timer interrupt raw\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "System timer interrupt raw"]
pub mod int_raw;
#[doc = "System timer interrupt clear\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "System timer interrupt clear"]
pub mod int_clr;
pub use crate::aes::{date, DATE};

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
    #[doc = "0x04..0x0c - system timer unit%s value update register"]
    #[inline(always)]
    pub const fn unit_op(self, n: usize) -> UNIT_OP {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <UNIT_OP>::from_ptr(self.ptr.wrapping_add(4 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x0c - system timer unit%s value update register"]
    #[inline(always)]
    pub fn unit_op_iter(self) -> crate::ArrayIter<UNIT_OP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 4, 2) }
    }
    #[doc = "0x0c..0x1c - Cluster UNIT%sLOAD, containing UNIT?_LOAD_HI, UNIT?_LOAD_LO"]
    #[inline(always)]
    pub const fn unitload(self, n: usize) -> UNITLOAD {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <UNITLOAD>::from_ptr(self.ptr.wrapping_add(12 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x1c - Cluster UNIT%sLOAD, containing UNIT?_LOAD_HI, UNIT?_LOAD_LO"]
    #[inline(always)]
    pub fn unitload_iter(self) -> crate::ArrayIter<UNITLOAD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 8, 2) }
    }
    #[doc = "0x1c..0x34 - Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
    #[inline(always)]
    pub const fn trgt(self, n: usize) -> TRGT {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TRGT>::from_ptr(self.ptr.wrapping_add(28 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c..0x34 - Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
    #[inline(always)]
    pub fn trgt_iter(self) -> crate::ArrayIter<TRGT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(28), 8, 3) }
    }
    #[doc = "0x34..0x40 - system timer comp%s target mode register"]
    #[inline(always)]
    pub const fn target_conf(self, n: usize) -> TARGET_CONF {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TARGET_CONF>::from_ptr(self.ptr.wrapping_add(52 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x34..0x40 - system timer comp%s target mode register"]
    #[inline(always)]
    pub fn target_conf_iter(self) -> crate::ArrayIter<TARGET_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(52), 4, 3) }
    }
    #[doc = "0x40..0x50 - Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
    #[inline(always)]
    pub const fn unit_value(self, n: usize) -> UNIT_VALUE {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <UNIT_VALUE>::from_ptr(self.ptr.wrapping_add(64 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x50 - Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
    #[inline(always)]
    pub fn unit_value_iter(self) -> crate::ArrayIter<UNIT_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 8, 2) }
    }
    #[doc = "0x50..0x5c - system timer comp%s conf sync register"]
    #[inline(always)]
    pub const fn comp_load(self, n: usize) -> COMP_LOAD {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <COMP_LOAD>::from_ptr(self.ptr.wrapping_add(80 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x5c - system timer comp%s conf sync register"]
    #[inline(always)]
    pub fn comp_load_iter(self) -> crate::ArrayIter<COMP_LOAD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 4, 3) }
    }
    #[doc = "0x5c..0x64 - system timer unit%s conf sync register"]
    #[inline(always)]
    pub const fn unit_load(self, n: usize) -> UNIT_LOAD {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <UNIT_LOAD>::from_ptr(self.ptr.wrapping_add(92 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x64 - system timer unit%s conf sync register"]
    #[inline(always)]
    pub fn unit_load_iter(self) -> crate::ArrayIter<UNIT_LOAD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 4, 2) }
    }
    #[doc = "0x64 - systimer interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - systimer interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - systimer interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - systimer interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74..0x8c - Cluster REAL_TARGET%s, containing REAL_TARGET?_LO, REAL_TARGET?_HI"]
    #[inline(always)]
    pub const fn real_target(self, n: usize) -> REAL_TARGET {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <REAL_TARGET>::from_ptr(self.ptr.wrapping_add(116 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x74..0x8c - Cluster REAL_TARGET%s, containing REAL_TARGET?_LO, REAL_TARGET?_HI"]
    #[inline(always)]
    pub fn real_target_iter(self) -> crate::ArrayIter<REAL_TARGET> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(116), 8, 3) }
    }
    #[doc = "0xfc - system timer version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Configure system timer clock\n\nRead-write, reset value `0x4600_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Configure system timer clock"]
pub mod conf;
#[doc = "system timer unit%s value update register\n\nRead-write, reset value `0`. Fields: [`R`](unit_op::R), [`W`](unit_op::W)."]
pub type UNIT_OP = crate::Reg<unit_op::UNIT_OP_SPEC>;
#[doc = "system timer unit%s value update register"]
pub mod unit_op;
#[doc = "Cluster UNIT%sLOAD, containing UNIT?_LOAD_HI, UNIT?_LOAD_LO"]
pub use self::unitload::UNITLOAD;
#[doc = r"Cluster"]
#[doc = "Cluster UNIT%sLOAD, containing UNIT?_LOAD_HI, UNIT?_LOAD_LO"]
pub mod unitload;
#[doc = "Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
pub use self::trgt::TRGT;
#[doc = r"Cluster"]
#[doc = "Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
pub mod trgt;
#[doc = "system timer comp%s target mode register\n\nRead-write, reset value `0`. Fields: [`R`](target_conf::R), [`W`](target_conf::W)."]
pub type TARGET_CONF = crate::Reg<target_conf::TARGET_CONF_SPEC>;
#[doc = "system timer comp%s target mode register"]
pub mod target_conf;
#[doc = "Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
pub use self::unit_value::UNIT_VALUE;
#[doc = r"Cluster"]
#[doc = "Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
pub mod unit_value;
#[doc = "system timer comp%s conf sync register\n\nWrite-only, reset value `0`. Fields: [`W`](comp_load::W)."]
pub type COMP_LOAD = crate::Reg<comp_load::COMP_LOAD_SPEC>;
#[doc = "system timer comp%s conf sync register"]
pub mod comp_load;
#[doc = "system timer unit%s conf sync register\n\nWrite-only, reset value `0`. Fields: [`W`](unit_load::W)."]
pub type UNIT_LOAD = crate::Reg<unit_load::UNIT_LOAD_SPEC>;
#[doc = "system timer unit%s conf sync register"]
pub mod unit_load;
#[doc = "systimer interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "systimer interrupt enable register"]
pub mod int_ena;
#[doc = "systimer interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "systimer interrupt raw register"]
pub mod int_raw;
#[doc = "systimer interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "systimer interrupt clear register"]
pub mod int_clr;
#[doc = "systimer interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "systimer interrupt status register"]
pub mod int_st;
#[doc = "Cluster REAL_TARGET%s, containing REAL_TARGET?_LO, REAL_TARGET?_HI"]
pub use self::real_target::REAL_TARGET;
#[doc = r"Cluster"]
#[doc = "Cluster REAL_TARGET%s, containing REAL_TARGET?_LO, REAL_TARGET?_HI"]
pub mod real_target;
#[doc = "system timer version control register\n\nRead-write, reset value `0x0220_1073`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "system timer version control register"]
pub mod date;

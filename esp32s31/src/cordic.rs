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
    #[doc = "0x00 - Cordic model config register"]
    #[inline(always)]
    pub const fn csr_cfg(self) -> CSR_CFG {
        unsafe { <CSR_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Cordic argument 1 config register"]
    #[inline(always)]
    pub const fn arg1(self) -> ARG1 {
        unsafe { <ARG1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Cordic argument 2 config register"]
    #[inline(always)]
    pub const fn arg2(self) -> ARG2 {
        unsafe { <ARG2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Cordic result 1 receive register"]
    #[inline(always)]
    pub const fn res1(self) -> RES1 {
        unsafe { <RES1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Cordic result 2 receive register"]
    #[inline(always)]
    pub const fn res2(self) -> RES2 {
        unsafe { <RES2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x28 - Cordic interrupt enable singal configuration register."]
    #[inline(always)]
    pub const fn io_int_ena(self) -> IO_INT_ENA {
        unsafe { <IO_INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Cordic interrupt raw singal status register."]
    #[inline(always)]
    pub const fn io_int_raw(self) -> IO_INT_RAW {
        unsafe { <IO_INT_RAW>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Cordic interrupt singal status register."]
    #[inline(always)]
    pub const fn io_int_st(self) -> IO_INT_ST {
        unsafe { <IO_INT_ST>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Cordic interrupt clear singal configuration register."]
    #[inline(always)]
    pub const fn io_int_clr(self) -> IO_INT_CLR {
        unsafe { <IO_INT_CLR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Cordic FIFO configuration register."]
    #[inline(always)]
    pub const fn fifo_cfg(self) -> FIFO_CFG {
        unsafe { <FIFO_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Cordic clk configuration register."]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Version register."]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
}
#[doc = "Cordic model config register\n\nRead-write, reset value `0`. Fields: [`R`](csr_cfg::R), [`W`](csr_cfg::W)."]
pub type CSR_CFG = crate::Reg<csr_cfg::CSR_CFG_SPEC>;
#[doc = "Cordic model config register"]
pub mod csr_cfg;
#[doc = "Cordic argument 1 config register\n\nRead-write, reset value `0`. Fields: [`R`](arg1::R), [`W`](arg1::W)."]
pub type ARG1 = crate::Reg<arg1::ARG1_SPEC>;
#[doc = "Cordic argument 1 config register"]
pub mod arg1;
#[doc = "Cordic argument 2 config register\n\nRead-write, reset value `0`. Fields: [`R`](arg2::R), [`W`](arg2::W)."]
pub type ARG2 = crate::Reg<arg2::ARG2_SPEC>;
#[doc = "Cordic argument 2 config register"]
pub mod arg2;
#[doc = "Cordic result 1 receive register\n\nRead-only, reset value `0`. Fields: [`R`](res1::R)."]
pub type RES1 = crate::Reg<res1::RES1_SPEC>;
#[doc = "Cordic result 1 receive register"]
pub mod res1;
#[doc = "Cordic result 2 receive register\n\nRead-only, reset value `0`. Fields: [`R`](res2::R)."]
pub type RES2 = crate::Reg<res2::RES2_SPEC>;
#[doc = "Cordic result 2 receive register"]
pub mod res2;
#[doc = "Cordic interrupt enable singal configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](io_int_ena::R), [`W`](io_int_ena::W)."]
pub type IO_INT_ENA = crate::Reg<io_int_ena::IO_INT_ENA_SPEC>;
#[doc = "Cordic interrupt enable singal configuration register."]
pub mod io_int_ena;
#[doc = "Cordic interrupt raw singal status register.\n\nRead-only, reset value `0`. Fields: [`R`](io_int_raw::R)."]
pub type IO_INT_RAW = crate::Reg<io_int_raw::IO_INT_RAW_SPEC>;
#[doc = "Cordic interrupt raw singal status register."]
pub mod io_int_raw;
#[doc = "Cordic interrupt singal status register.\n\nRead-only, reset value `0`. Fields: [`R`](io_int_st::R)."]
pub type IO_INT_ST = crate::Reg<io_int_st::IO_INT_ST_SPEC>;
#[doc = "Cordic interrupt singal status register."]
pub mod io_int_st;
#[doc = "Cordic interrupt clear singal configuration register.\n\nWrite-only, reset value `0`. Fields: [`W`](io_int_clr::W)."]
pub type IO_INT_CLR = crate::Reg<io_int_clr::IO_INT_CLR_SPEC>;
#[doc = "Cordic interrupt clear singal configuration register."]
pub mod io_int_clr;
#[doc = "Cordic FIFO configuration register.\n\nWrite-only, reset value `0`. Fields: [`W`](fifo_cfg::W)."]
pub type FIFO_CFG = crate::Reg<fifo_cfg::FIFO_CFG_SPEC>;
#[doc = "Cordic FIFO configuration register."]
pub mod fifo_cfg;
#[doc = "Cordic clk configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Cordic clk configuration register."]
pub mod clk;
#[doc = "Version register.\n\nRead-write, reset value `0x0241_1250`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Version register."]
pub mod version;

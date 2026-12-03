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
    #[doc = "0x00 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg0(self) -> CHNL0_CFG0 {
        unsafe { <CHNL0_CFG0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg1(self) -> CHNL0_CFG1 {
        unsafe { <CHNL0_CFG1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg2(self) -> CHNL0_CFG2 {
        unsafe { <CHNL0_CFG2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg3(self) -> CHNL0_CFG3 {
        unsafe { <CHNL0_CFG3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg4(self) -> CHNL0_CFG4 {
        unsafe { <CHNL0_CFG4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg5(self) -> CHNL0_CFG5 {
        unsafe { <CHNL0_CFG5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_cfg6(self) -> CHNL0_CFG6 {
        unsafe { <CHNL0_CFG6>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl0_fifo_ctrl(self) -> CHNL0_FIFO_CTRL {
        unsafe { <CHNL0_FIFO_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Raw interrupt status"]
    #[inline(always)]
    pub const fn chnl0_int_raw(self) -> CHNL0_INT_RAW {
        unsafe { <CHNL0_INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Masked interrupt status"]
    #[inline(always)]
    pub const fn chnl0_int_st(self) -> CHNL0_INT_ST {
        unsafe { <CHNL0_INT_ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn chnl0_int_ena(self) -> CHNL0_INT_ENA {
        unsafe { <CHNL0_INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Interrupt clear bits"]
    #[inline(always)]
    pub const fn chnl0_int_clr(self) -> CHNL0_INT_CLR {
        unsafe { <CHNL0_INT_CLR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Status Registers"]
    #[inline(always)]
    pub const fn chnl0_out_cnt(self) -> CHNL0_OUT_CNT {
        unsafe { <CHNL0_OUT_CNT>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Status Registers"]
    #[inline(always)]
    pub const fn chnl0_trace0(self) -> CHNL0_TRACE0 {
        unsafe { <CHNL0_TRACE0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Debug Register1"]
    #[inline(always)]
    pub const fn chnl0_trace1(self) -> CHNL0_TRACE1 {
        unsafe { <CHNL0_TRACE1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg0(self) -> CHNL1_CFG0 {
        unsafe { <CHNL1_CFG0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg1(self) -> CHNL1_CFG1 {
        unsafe { <CHNL1_CFG1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg2(self) -> CHNL1_CFG2 {
        unsafe { <CHNL1_CFG2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg3(self) -> CHNL1_CFG3 {
        unsafe { <CHNL1_CFG3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg4(self) -> CHNL1_CFG4 {
        unsafe { <CHNL1_CFG4>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg5(self) -> CHNL1_CFG5 {
        unsafe { <CHNL1_CFG5>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_cfg6(self) -> CHNL1_CFG6 {
        unsafe { <CHNL1_CFG6>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Control and configuration registers"]
    #[inline(always)]
    pub const fn chnl1_fifo_ctrl(self) -> CHNL1_FIFO_CTRL {
        unsafe { <CHNL1_FIFO_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Raw interrupt status"]
    #[inline(always)]
    pub const fn chnl1_int_raw(self) -> CHNL1_INT_RAW {
        unsafe { <CHNL1_INT_RAW>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Masked interrupt status"]
    #[inline(always)]
    pub const fn chnl1_int_st(self) -> CHNL1_INT_ST {
        unsafe { <CHNL1_INT_ST>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn chnl1_int_ena(self) -> CHNL1_INT_ENA {
        unsafe { <CHNL1_INT_ENA>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn chnl1_int_clr(self) -> CHNL1_INT_CLR {
        unsafe { <CHNL1_INT_CLR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Status Registers"]
    #[inline(always)]
    pub const fn chnl1_out_cnt(self) -> CHNL1_OUT_CNT {
        unsafe { <CHNL1_OUT_CNT>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Status Registers"]
    #[inline(always)]
    pub const fn chnl1_trace0(self) -> CHNL1_TRACE0 {
        unsafe { <CHNL1_TRACE0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Debug Register1"]
    #[inline(always)]
    pub const fn chnl1_trace1(self) -> CHNL1_TRACE1 {
        unsafe { <CHNL1_TRACE1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0xf8 - Control and configuration"]
    #[inline(always)]
    pub const fn sys(self) -> SYS {
        unsafe { <SYS>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Control and configuration registers"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x07`. Fields: [`R`](chnl0_cfg0::R), [`W`](chnl0_cfg0::W)."]
pub type CHNL0_CFG0 = crate::Reg<chnl0_cfg0::CHNL0_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_cfg1::R), [`W`](chnl0_cfg1::W)."]
pub type CHNL0_CFG1 = crate::Reg<chnl0_cfg1::CHNL0_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_cfg2::R), [`W`](chnl0_cfg2::W)."]
pub type CHNL0_CFG2 = crate::Reg<chnl0_cfg2::CHNL0_CFG2_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg2;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](chnl0_cfg3::W)."]
pub type CHNL0_CFG3 = crate::Reg<chnl0_cfg3::CHNL0_CFG3_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg3;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_cfg4::R), [`W`](chnl0_cfg4::W)."]
pub type CHNL0_CFG4 = crate::Reg<chnl0_cfg4::CHNL0_CFG4_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg4;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_cfg5::R), [`W`](chnl0_cfg5::W)."]
pub type CHNL0_CFG5 = crate::Reg<chnl0_cfg5::CHNL0_CFG5_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg5;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_cfg6::R), [`W`](chnl0_cfg6::W)."]
pub type CHNL0_CFG6 = crate::Reg<chnl0_cfg6::CHNL0_CFG6_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_cfg6;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](chnl0_fifo_ctrl::W)."]
pub type CHNL0_FIFO_CTRL = crate::Reg<chnl0_fifo_ctrl::CHNL0_FIFO_CTRL_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl0_fifo_ctrl;
#[doc = "Raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_int_raw::R), [`W`](chnl0_int_raw::W)."]
pub type CHNL0_INT_RAW = crate::Reg<chnl0_int_raw::CHNL0_INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod chnl0_int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](chnl0_int_st::R)."]
pub type CHNL0_INT_ST = crate::Reg<chnl0_int_st::CHNL0_INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod chnl0_int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](chnl0_int_ena::R), [`W`](chnl0_int_ena::W)."]
pub type CHNL0_INT_ENA = crate::Reg<chnl0_int_ena::CHNL0_INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod chnl0_int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](chnl0_int_clr::W)."]
pub type CHNL0_INT_CLR = crate::Reg<chnl0_int_clr::CHNL0_INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod chnl0_int_clr;
#[doc = "Status Registers\n\nRead-only, reset value `0`. Fields: [`R`](chnl0_out_cnt::R)."]
pub type CHNL0_OUT_CNT = crate::Reg<chnl0_out_cnt::CHNL0_OUT_CNT_SPEC>;
#[doc = "Status Registers"]
pub mod chnl0_out_cnt;
#[doc = "Status Registers\n\nRead-only, reset value `0`. Fields: [`R`](chnl0_trace0::R)."]
pub type CHNL0_TRACE0 = crate::Reg<chnl0_trace0::CHNL0_TRACE0_SPEC>;
#[doc = "Status Registers"]
pub mod chnl0_trace0;
#[doc = "Debug Register1\n\nRead-only, reset value `0`. Fields: [`R`](chnl0_trace1::R)."]
pub type CHNL0_TRACE1 = crate::Reg<chnl0_trace1::CHNL0_TRACE1_SPEC>;
#[doc = "Debug Register1"]
pub mod chnl0_trace1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x07`. Fields: [`R`](chnl1_cfg0::R), [`W`](chnl1_cfg0::W)."]
pub type CHNL1_CFG0 = crate::Reg<chnl1_cfg0::CHNL1_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_cfg1::R), [`W`](chnl1_cfg1::W)."]
pub type CHNL1_CFG1 = crate::Reg<chnl1_cfg1::CHNL1_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_cfg2::R), [`W`](chnl1_cfg2::W)."]
pub type CHNL1_CFG2 = crate::Reg<chnl1_cfg2::CHNL1_CFG2_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg2;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](chnl1_cfg3::W)."]
pub type CHNL1_CFG3 = crate::Reg<chnl1_cfg3::CHNL1_CFG3_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg3;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_cfg4::R), [`W`](chnl1_cfg4::W)."]
pub type CHNL1_CFG4 = crate::Reg<chnl1_cfg4::CHNL1_CFG4_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg4;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_cfg5::R), [`W`](chnl1_cfg5::W)."]
pub type CHNL1_CFG5 = crate::Reg<chnl1_cfg5::CHNL1_CFG5_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg5;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_cfg6::R), [`W`](chnl1_cfg6::W)."]
pub type CHNL1_CFG6 = crate::Reg<chnl1_cfg6::CHNL1_CFG6_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_cfg6;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](chnl1_fifo_ctrl::W)."]
pub type CHNL1_FIFO_CTRL = crate::Reg<chnl1_fifo_ctrl::CHNL1_FIFO_CTRL_SPEC>;
#[doc = "Control and configuration registers"]
pub mod chnl1_fifo_ctrl;
#[doc = "Raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_int_raw::R), [`W`](chnl1_int_raw::W)."]
pub type CHNL1_INT_RAW = crate::Reg<chnl1_int_raw::CHNL1_INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod chnl1_int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](chnl1_int_st::R)."]
pub type CHNL1_INT_ST = crate::Reg<chnl1_int_st::CHNL1_INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod chnl1_int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](chnl1_int_ena::R), [`W`](chnl1_int_ena::W)."]
pub type CHNL1_INT_ENA = crate::Reg<chnl1_int_ena::CHNL1_INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod chnl1_int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](chnl1_int_clr::W)."]
pub type CHNL1_INT_CLR = crate::Reg<chnl1_int_clr::CHNL1_INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod chnl1_int_clr;
#[doc = "Status Registers\n\nRead-only, reset value `0`. Fields: [`R`](chnl1_out_cnt::R)."]
pub type CHNL1_OUT_CNT = crate::Reg<chnl1_out_cnt::CHNL1_OUT_CNT_SPEC>;
#[doc = "Status Registers"]
pub mod chnl1_out_cnt;
#[doc = "Status Registers\n\nRead-only, reset value `0`. Fields: [`R`](chnl1_trace0::R)."]
pub type CHNL1_TRACE0 = crate::Reg<chnl1_trace0::CHNL1_TRACE0_SPEC>;
#[doc = "Status Registers"]
pub mod chnl1_trace0;
#[doc = "Debug Register1\n\nRead-only, reset value `0`. Fields: [`R`](chnl1_trace1::R)."]
pub type CHNL1_TRACE1 = crate::Reg<chnl1_trace1::CHNL1_TRACE1_SPEC>;
#[doc = "Debug Register1"]
pub mod chnl1_trace1;
#[doc = "Control and configuration\n\nRead-write, reset value `0`. Fields: [`R`](sys::R), [`W`](sys::W)."]
pub type SYS = crate::Reg<sys::SYS_SPEC>;
#[doc = "Control and configuration"]
pub mod sys;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0240_7240`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Control and configuration registers"]
pub mod date;

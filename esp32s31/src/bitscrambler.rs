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
    pub const fn tx_inst_cfg0(self) -> TX_INST_CFG0 {
        unsafe { <TX_INST_CFG0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Control and configuration registers"]
    #[inline(always)]
    pub const fn tx_inst_cfg1(self) -> TX_INST_CFG1 {
        unsafe { <TX_INST_CFG1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_inst_cfg0(self) -> RX_INST_CFG0 {
        unsafe { <RX_INST_CFG0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_inst_cfg1(self) -> RX_INST_CFG1 {
        unsafe { <RX_INST_CFG1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Control and configuration registers"]
    #[inline(always)]
    pub const fn tx_lut_cfg0(self) -> TX_LUT_CFG0 {
        unsafe { <TX_LUT_CFG0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Control and configuration registers"]
    #[inline(always)]
    pub const fn tx_lut_cfg1(self) -> TX_LUT_CFG1 {
        unsafe { <TX_LUT_CFG1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_lut_cfg0(self) -> RX_LUT_CFG0 {
        unsafe { <RX_LUT_CFG0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_lut_cfg1(self) -> RX_LUT_CFG1 {
        unsafe { <RX_LUT_CFG1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Control and configuration registers"]
    #[inline(always)]
    pub const fn tx_tailing_bits(self) -> TX_TAILING_BITS {
        unsafe { <TX_TAILING_BITS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_tailing_bits(self) -> RX_TAILING_BITS {
        unsafe { <RX_TAILING_BITS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Control and configuration registers"]
    #[inline(always)]
    pub const fn tx_ctrl(self) -> TX_CTRL {
        unsafe { <TX_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Control and configuration registers"]
    #[inline(always)]
    pub const fn rx_ctrl(self) -> RX_CTRL {
        unsafe { <RX_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Status registers"]
    #[inline(always)]
    pub const fn tx_state(self) -> TX_STATE {
        unsafe { <TX_STATE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Status registers"]
    #[inline(always)]
    pub const fn rx_state(self) -> RX_STATE {
        unsafe { <RX_STATE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - TX Counter cfg registers"]
    #[inline(always)]
    pub const fn tx_cnt_cfg(self) -> TX_CNT_CFG {
        unsafe { <TX_CNT_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - RX Counter cfg registers"]
    #[inline(always)]
    pub const fn rx_cnt_cfg(self) -> RX_CNT_CFG {
        unsafe { <RX_CNT_CFG>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - TX Counter state registers"]
    #[inline(always)]
    pub const fn tx_cnt_state(self) -> TX_CNT_STATE {
        unsafe { <TX_CNT_STATE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - RX Counter state registers"]
    #[inline(always)]
    pub const fn rx_cnt_state(self) -> RX_CNT_STATE {
        unsafe { <RX_CNT_STATE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0xf8 - Control and configuration registers"]
    #[inline(always)]
    pub const fn sys(self) -> SYS {
        unsafe { <SYS>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Control and configuration registers"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](tx_inst_cfg0::R), [`W`](tx_inst_cfg0::W)."]
pub type TX_INST_CFG0 = crate::Reg<tx_inst_cfg0::TX_INST_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_inst_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x04`. Fields: [`R`](tx_inst_cfg1::R), [`W`](tx_inst_cfg1::W)."]
pub type TX_INST_CFG1 = crate::Reg<tx_inst_cfg1::TX_INST_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_inst_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](rx_inst_cfg0::R), [`W`](rx_inst_cfg0::W)."]
pub type RX_INST_CFG0 = crate::Reg<rx_inst_cfg0::RX_INST_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_inst_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0c`. Fields: [`R`](rx_inst_cfg1::R), [`W`](rx_inst_cfg1::W)."]
pub type RX_INST_CFG1 = crate::Reg<rx_inst_cfg1::RX_INST_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_inst_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](tx_lut_cfg0::R), [`W`](tx_lut_cfg0::W)."]
pub type TX_LUT_CFG0 = crate::Reg<tx_lut_cfg0::TX_LUT_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_lut_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x14`. Fields: [`R`](tx_lut_cfg1::R), [`W`](tx_lut_cfg1::W)."]
pub type TX_LUT_CFG1 = crate::Reg<tx_lut_cfg1::TX_LUT_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_lut_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](rx_lut_cfg0::R), [`W`](rx_lut_cfg0::W)."]
pub type RX_LUT_CFG0 = crate::Reg<rx_lut_cfg0::RX_LUT_CFG0_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_lut_cfg0;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x1c`. Fields: [`R`](rx_lut_cfg1::R), [`W`](rx_lut_cfg1::W)."]
pub type RX_LUT_CFG1 = crate::Reg<rx_lut_cfg1::RX_LUT_CFG1_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_lut_cfg1;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](tx_tailing_bits::R), [`W`](tx_tailing_bits::W)."]
pub type TX_TAILING_BITS = crate::Reg<tx_tailing_bits::TX_TAILING_BITS_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_tailing_bits;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](rx_tailing_bits::R), [`W`](rx_tailing_bits::W)."]
pub type RX_TAILING_BITS = crate::Reg<rx_tailing_bits::RX_TAILING_BITS_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_tailing_bits;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x04`. Fields: [`R`](tx_ctrl::R), [`W`](tx_ctrl::W)."]
pub type TX_CTRL = crate::Reg<tx_ctrl::TX_CTRL_SPEC>;
#[doc = "Control and configuration registers"]
pub mod tx_ctrl;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x04`. Fields: [`R`](rx_ctrl::R), [`W`](rx_ctrl::W)."]
pub type RX_CTRL = crate::Reg<rx_ctrl::RX_CTRL_SPEC>;
#[doc = "Control and configuration registers"]
pub mod rx_ctrl;
#[doc = "Status registers\n\nRead-write, reset value `0x11`. Fields: [`R`](tx_state::R), [`W`](tx_state::W)."]
pub type TX_STATE = crate::Reg<tx_state::TX_STATE_SPEC>;
#[doc = "Status registers"]
pub mod tx_state;
#[doc = "Status registers\n\nRead-write, reset value `0x01`. Fields: [`R`](rx_state::R), [`W`](rx_state::W)."]
pub type RX_STATE = crate::Reg<rx_state::RX_STATE_SPEC>;
#[doc = "Status registers"]
pub mod rx_state;
#[doc = "TX Counter cfg registers\n\nRead-write, reset value `0`. Fields: [`R`](tx_cnt_cfg::R), [`W`](tx_cnt_cfg::W)."]
pub type TX_CNT_CFG = crate::Reg<tx_cnt_cfg::TX_CNT_CFG_SPEC>;
#[doc = "TX Counter cfg registers"]
pub mod tx_cnt_cfg;
#[doc = "RX Counter cfg registers\n\nRead-write, reset value `0`. Fields: [`R`](rx_cnt_cfg::R), [`W`](rx_cnt_cfg::W)."]
pub type RX_CNT_CFG = crate::Reg<rx_cnt_cfg::RX_CNT_CFG_SPEC>;
#[doc = "RX Counter cfg registers"]
pub mod rx_cnt_cfg;
#[doc = "TX Counter state registers\n\nRead-only, reset value `0`. Fields: [`R`](tx_cnt_state::R)."]
pub type TX_CNT_STATE = crate::Reg<tx_cnt_state::TX_CNT_STATE_SPEC>;
#[doc = "TX Counter state registers"]
pub mod tx_cnt_state;
#[doc = "RX Counter state registers\n\nRead-only, reset value `0`. Fields: [`R`](rx_cnt_state::R)."]
pub type RX_CNT_STATE = crate::Reg<rx_cnt_state::RX_CNT_STATE_SPEC>;
#[doc = "RX Counter state registers"]
pub mod rx_cnt_state;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](sys::R), [`W`](sys::W)."]
pub type SYS = crate::Reg<sys::SYS_SPEC>;
#[doc = "Control and configuration registers"]
pub mod sys;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0250_1170`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Control and configuration registers"]
pub mod version;

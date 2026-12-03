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
    #[doc = "0x00 - DMA configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - TX FIFO status register"]
    #[inline(always)]
    pub const fn out_status(self) -> OUT_STATUS {
        unsafe { <OUT_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x1c - RX FIFO status register"]
    #[inline(always)]
    pub const fn in_status(self) -> IN_STATUS {
        unsafe { <IN_STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x24 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - DMA configuration register"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Status register of receiving data"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Status register of transmitting data"]
    #[inline(always)]
    pub const fn state1(self) -> STATE1 {
        unsafe { <STATE1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Transmit descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Receive descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Receive descriptor address when errors occur"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Transmit descriptor address before the last transmit descriptor"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - AHB test register"]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Address of current receive descriptor"]
    #[inline(always)]
    pub const fn dma_in_dscr(self) -> DMA_IN_DSCR {
        unsafe { <DMA_IN_DSCR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Address of last receive descriptor"]
    #[inline(always)]
    pub const fn dma_in_dscr_bf0(self) -> DMA_IN_DSCR_BF0 {
        unsafe { <DMA_IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x58 - Address of current transmit descriptor"]
    #[inline(always)]
    pub const fn dma_out_dscr(self) -> DMA_OUT_DSCR {
        unsafe { <DMA_OUT_DSCR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Address of last transmit descriptor"]
    #[inline(always)]
    pub const fn dma_out_dscr_bf0(self) -> DMA_OUT_DSCR_BF0 {
        unsafe { <DMA_OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x64 - AES/SHA select register"]
    #[inline(always)]
    pub const fn aes_sha_select(self) -> AES_SHA_SELECT {
        unsafe { <AES_SHA_SELECT>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Power control register"]
    #[inline(always)]
    pub const fn pd_conf(self) -> PD_CONF {
        unsafe { <PD_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0xfc - Crypto DMA version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "DMA configuration register\n\nRead-write, reset value `0x0100`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "DMA configuration register"]
pub mod conf;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod out_link;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0x0010_0000`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod in_link;
#[doc = "DMA configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "DMA configuration register"]
pub mod conf1;
#[doc = "AHB test register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = "AHB test register"]
pub mod ahb_test;
#[doc = "AES/SHA select register\n\nRead-write, reset value `0`. Fields: [`R`](aes_sha_select::R), [`W`](aes_sha_select::W)."]
pub type AES_SHA_SELECT = crate::Reg<aes_sha_select::AES_SHA_SELECT_SPEC>;
#[doc = "AES/SHA select register"]
pub mod aes_sha_select;
#[doc = "Power control register\n\nRead-write, reset value `0x20`. Fields: [`R`](pd_conf::R), [`W`](pd_conf::W)."]
pub type PD_CONF = crate::Reg<pd_conf::PD_CONF_SPEC>;
#[doc = "Power control register"]
pub mod pd_conf;
pub use crate::aes::{date, DATE};
#[doc = "Raw interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "TX FIFO status register\n\nRead-only, reset value `0x02`. Fields: [`R`](out_status::R)."]
pub type OUT_STATUS = crate::Reg<out_status::OUT_STATUS_SPEC>;
#[doc = "TX FIFO status register"]
pub mod out_status;
#[doc = "RX FIFO status register\n\nRead-only, reset value `0x02`. Fields: [`R`](in_status::R)."]
pub type IN_STATUS = crate::Reg<in_status::IN_STATUS_SPEC>;
#[doc = "RX FIFO status register"]
pub mod in_status;
#[doc = "Status register of receiving data\n\nRead-only, reset value `0`. Fields: [`R`](state0::R)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "Status register of receiving data"]
pub mod state0;
#[doc = "Status register of transmitting data\n\nRead-only, reset value `0`. Fields: [`R`](state1::R)."]
pub type STATE1 = crate::Reg<state1::STATE1_SPEC>;
#[doc = "Status register of transmitting data"]
pub mod state1;
#[doc = "Transmit descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Transmit descriptor address when EOF occurs"]
pub mod out_eof_des_addr;
#[doc = "Receive descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "Receive descriptor address when EOF occurs"]
pub mod in_suc_eof_des_addr;
#[doc = "Receive descriptor address when errors occur\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "Receive descriptor address when errors occur"]
pub mod in_err_eof_des_addr;
#[doc = "Transmit descriptor address before the last transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "Transmit descriptor address before the last transmit descriptor"]
pub mod out_eof_bfr_des_addr;
#[doc = "Address of current receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_dscr::R)."]
pub type DMA_IN_DSCR = crate::Reg<dma_in_dscr::DMA_IN_DSCR_SPEC>;
#[doc = "Address of current receive descriptor"]
pub mod dma_in_dscr;
#[doc = "Address of last receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_dscr_bf0::R)."]
pub type DMA_IN_DSCR_BF0 = crate::Reg<dma_in_dscr_bf0::DMA_IN_DSCR_BF0_SPEC>;
#[doc = "Address of last receive descriptor"]
pub mod dma_in_dscr_bf0;
#[doc = "Address of current transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_dscr::R)."]
pub type DMA_OUT_DSCR = crate::Reg<dma_out_dscr::DMA_OUT_DSCR_SPEC>;
#[doc = "Address of current transmit descriptor"]
pub mod dma_out_dscr;
#[doc = "Address of last transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_dscr_bf0::R)."]
pub type DMA_OUT_DSCR_BF0 = crate::Reg<dma_out_dscr_bf0::DMA_OUT_DSCR_BF0_SPEC>;
#[doc = "Address of last transmit descriptor"]
pub mod dma_out_dscr_bf0;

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
    #[doc = "0x00 - UHCI configuration register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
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
    #[doc = "0x14 - DMA data-output status register"]
    #[inline(always)]
    pub const fn dma_out_status(self) -> DMA_OUT_STATUS {
        unsafe { <DMA_OUT_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Push control register of TX FIFO"]
    #[inline(always)]
    pub const fn dma_out_push(self) -> DMA_OUT_PUSH {
        unsafe { <DMA_OUT_PUSH>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - UHCI data-input status register"]
    #[inline(always)]
    pub const fn dma_in_status(self) -> DMA_IN_STATUS {
        unsafe { <DMA_IN_STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Pop control register of RX FIFO"]
    #[inline(always)]
    pub const fn dma_in_pop(self) -> DMA_IN_POP {
        unsafe { <DMA_IN_POP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn dma_out_link(self) -> DMA_OUT_LINK {
        unsafe { <DMA_OUT_LINK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn dma_in_link(self) -> DMA_IN_LINK {
        unsafe { <DMA_IN_LINK>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - UHCI configuration register"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - UHCI decoder status register"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - UHCI encoder status register"]
    #[inline(always)]
    pub const fn state1(self) -> STATE1 {
        unsafe { <STATE1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Outlink descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn dma_out_eof_des_addr(self) -> DMA_OUT_EOF_DES_ADDR {
        unsafe { <DMA_OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Inlink descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn dma_in_suc_eof_des_addr(self) -> DMA_IN_SUC_EOF_DES_ADDR {
        unsafe { <DMA_IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Inlink descriptor address when errors occur"]
    #[inline(always)]
    pub const fn dma_in_err_eof_des_addr(self) -> DMA_IN_ERR_EOF_DES_ADDR {
        unsafe { <DMA_IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Outlink descriptor address before the last transmit descriptor"]
    #[inline(always)]
    pub const fn dma_out_eof_bfr_des_addr(self) -> DMA_OUT_EOF_BFR_DES_ADDR {
        unsafe { <DMA_OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - AHB test register"]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - The third word of the next receive descriptor"]
    #[inline(always)]
    pub const fn dma_in_dscr(self) -> DMA_IN_DSCR {
        unsafe { <DMA_IN_DSCR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - The third word of current receive descriptor"]
    #[inline(always)]
    pub const fn dma_in_dscr_bf0(self) -> DMA_IN_DSCR_BF0 {
        unsafe { <DMA_IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x58 - The third word of the next transmit descriptor"]
    #[inline(always)]
    pub const fn dma_out_dscr(self) -> DMA_OUT_DSCR {
        unsafe { <DMA_OUT_DSCR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - The third word of current transmit descriptor"]
    #[inline(always)]
    pub const fn dma_out_dscr_bf0(self) -> DMA_OUT_DSCR_BF0 {
        unsafe { <DMA_OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x64 - Escape character configuration"]
    #[inline(always)]
    pub const fn escape_conf(self) -> ESCAPE_CONF {
        unsafe { <ESCAPE_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Timeout configuration"]
    #[inline(always)]
    pub const fn hung_conf(self) -> HUNG_CONF {
        unsafe { <HUNG_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70 - UHCI packet header register"]
    #[inline(always)]
    pub const fn rx_head(self) -> RX_HEAD {
        unsafe { <RX_HEAD>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - UHCI quick_sent configuration register"]
    #[inline(always)]
    pub const fn quick_sent(self) -> QUICK_SENT {
        unsafe { <QUICK_SENT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78..0xb0 - Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
    #[inline(always)]
    pub const fn q(self, n: usize) -> Q {
        #[allow(clippy::no_effect)]
        [(); 7][n];
        unsafe { <Q>::from_ptr(self.ptr.wrapping_add(120 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x78..0xb0 - Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
    #[inline(always)]
    pub fn q_iter(self) -> crate::ArrayIter<Q> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(120), 8, 7) }
    }
    #[doc = "0xb0..0xc0 - Escape sequence configuration register %s"]
    #[inline(always)]
    pub const fn esc_conf(self, n: usize) -> ESC_CONF {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <ESC_CONF>::from_ptr(self.ptr.wrapping_add(176 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xb0..0xc0 - Escape sequence configuration register %s"]
    #[inline(always)]
    pub fn esc_conf_iter(self) -> crate::ArrayIter<ESC_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(176), 4, 4) }
    }
    #[doc = "0xc0 - Configure register for packet length"]
    #[inline(always)]
    pub const fn pkt_thres(self) -> PKT_THRES {
        unsafe { <PKT_THRES>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xfc - UHCI version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "UHCI configuration register\n\nRead-write, reset value `0x0037_0100`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "UHCI configuration register"]
pub mod conf0;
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
#[doc = "DMA data-output status register\n\nRead-only, reset value `0x02`. Fields: [`R`](dma_out_status::R)."]
pub type DMA_OUT_STATUS = crate::Reg<dma_out_status::DMA_OUT_STATUS_SPEC>;
#[doc = "DMA data-output status register"]
pub mod dma_out_status;
#[doc = "Push control register of TX FIFO\n\nRead-write, reset value `0`. Fields: [`R`](dma_out_push::R), [`W`](dma_out_push::W)."]
pub type DMA_OUT_PUSH = crate::Reg<dma_out_push::DMA_OUT_PUSH_SPEC>;
#[doc = "Push control register of TX FIFO"]
pub mod dma_out_push;
#[doc = "UHCI data-input status register\n\nRead-only, reset value `0x02`. Fields: [`R`](dma_in_status::R)."]
pub type DMA_IN_STATUS = crate::Reg<dma_in_status::DMA_IN_STATUS_SPEC>;
#[doc = "UHCI data-input status register"]
pub mod dma_in_status;
#[doc = "Pop control register of RX FIFO\n\nRead-write, reset value `0`. Fields: [`R`](dma_in_pop::R), [`W`](dma_in_pop::W)."]
pub type DMA_IN_POP = crate::Reg<dma_in_pop::DMA_IN_POP_SPEC>;
#[doc = "Pop control register of RX FIFO"]
pub mod dma_in_pop;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0`. Fields: [`R`](dma_out_link::R), [`W`](dma_out_link::W)."]
pub type DMA_OUT_LINK = crate::Reg<dma_out_link::DMA_OUT_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod dma_out_link;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0x0010_0000`. Fields: [`R`](dma_in_link::R), [`W`](dma_in_link::W)."]
pub type DMA_IN_LINK = crate::Reg<dma_in_link::DMA_IN_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod dma_in_link;
#[doc = "UHCI configuration register\n\nRead-write, reset value `0x33`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "UHCI configuration register"]
pub mod conf1;
#[doc = "UHCI decoder status register\n\nRead-only, reset value `0`. Fields: [`R`](state0::R)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "UHCI decoder status register"]
pub mod state0;
#[doc = "UHCI encoder status register\n\nRead-only, reset value `0`. Fields: [`R`](state1::R)."]
pub type STATE1 = crate::Reg<state1::STATE1_SPEC>;
#[doc = "UHCI encoder status register"]
pub mod state1;
#[doc = "Outlink descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_eof_des_addr::R)."]
pub type DMA_OUT_EOF_DES_ADDR = crate::Reg<dma_out_eof_des_addr::DMA_OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Outlink descriptor address when EOF occurs"]
pub mod dma_out_eof_des_addr;
#[doc = "Inlink descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_suc_eof_des_addr::R)."]
pub type DMA_IN_SUC_EOF_DES_ADDR =
    crate::Reg<dma_in_suc_eof_des_addr::DMA_IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "Inlink descriptor address when EOF occurs"]
pub mod dma_in_suc_eof_des_addr;
#[doc = "Inlink descriptor address when errors occur\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_err_eof_des_addr::R)."]
pub type DMA_IN_ERR_EOF_DES_ADDR =
    crate::Reg<dma_in_err_eof_des_addr::DMA_IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "Inlink descriptor address when errors occur"]
pub mod dma_in_err_eof_des_addr;
#[doc = "Outlink descriptor address before the last transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_eof_bfr_des_addr::R)."]
pub type DMA_OUT_EOF_BFR_DES_ADDR =
    crate::Reg<dma_out_eof_bfr_des_addr::DMA_OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "Outlink descriptor address before the last transmit descriptor"]
pub mod dma_out_eof_bfr_des_addr;
#[doc = "AHB test register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = "AHB test register"]
pub mod ahb_test;
#[doc = "The third word of the next receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_dscr::R)."]
pub type DMA_IN_DSCR = crate::Reg<dma_in_dscr::DMA_IN_DSCR_SPEC>;
#[doc = "The third word of the next receive descriptor"]
pub mod dma_in_dscr;
#[doc = "The third word of current receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_in_dscr_bf0::R)."]
pub type DMA_IN_DSCR_BF0 = crate::Reg<dma_in_dscr_bf0::DMA_IN_DSCR_BF0_SPEC>;
#[doc = "The third word of current receive descriptor"]
pub mod dma_in_dscr_bf0;
#[doc = "The third word of the next transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_dscr::R)."]
pub type DMA_OUT_DSCR = crate::Reg<dma_out_dscr::DMA_OUT_DSCR_SPEC>;
#[doc = "The third word of the next transmit descriptor"]
pub mod dma_out_dscr;
#[doc = "The third word of current transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](dma_out_dscr_bf0::R)."]
pub type DMA_OUT_DSCR_BF0 = crate::Reg<dma_out_dscr_bf0::DMA_OUT_DSCR_BF0_SPEC>;
#[doc = "The third word of current transmit descriptor"]
pub mod dma_out_dscr_bf0;
#[doc = "Escape character configuration\n\nRead-write, reset value `0x33`. Fields: [`R`](escape_conf::R), [`W`](escape_conf::W)."]
pub type ESCAPE_CONF = crate::Reg<escape_conf::ESCAPE_CONF_SPEC>;
#[doc = "Escape character configuration"]
pub mod escape_conf;
#[doc = "Timeout configuration\n\nRead-write, reset value `0x0081_0810`. Fields: [`R`](hung_conf::R), [`W`](hung_conf::W)."]
pub type HUNG_CONF = crate::Reg<hung_conf::HUNG_CONF_SPEC>;
#[doc = "Timeout configuration"]
pub mod hung_conf;
#[doc = "UHCI packet header register\n\nRead-only, reset value `0`. Fields: [`R`](rx_head::R)."]
pub type RX_HEAD = crate::Reg<rx_head::RX_HEAD_SPEC>;
#[doc = "UHCI packet header register"]
pub mod rx_head;
#[doc = "UHCI quick_sent configuration register\n\nRead-write, reset value `0`. Fields: [`R`](quick_sent::R), [`W`](quick_sent::W)."]
pub type QUICK_SENT = crate::Reg<quick_sent::QUICK_SENT_SPEC>;
#[doc = "UHCI quick_sent configuration register"]
pub mod quick_sent;
#[doc = "Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
pub use self::q::Q;
#[doc = r"Cluster"]
#[doc = "Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
pub mod q;
#[doc = "Escape sequence configuration register %s\n\nRead-write, reset value `0x00dc_dbc0`. Fields: [`R`](esc_conf::R), [`W`](esc_conf::W)."]
pub type ESC_CONF = crate::Reg<esc_conf::ESC_CONF_SPEC>;
#[doc = "Escape sequence configuration register %s"]
pub mod esc_conf;
#[doc = "Configure register for packet length\n\nRead-write, reset value `0x80`. Fields: [`R`](pkt_thres::R), [`W`](pkt_thres::W)."]
pub type PKT_THRES = crate::Reg<pkt_thres::PKT_THRES_SPEC>;
#[doc = "Configure register for packet length"]
pub mod pkt_thres;
pub use crate::aes::{date, DATE};

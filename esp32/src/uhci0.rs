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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn dma_out_status(self) -> DMA_OUT_STATUS {
        unsafe { <DMA_OUT_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn dma_out_push(self) -> DMA_OUT_PUSH {
        unsafe { <DMA_OUT_PUSH>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn dma_in_status(self) -> DMA_IN_STATUS {
        unsafe { <DMA_IN_STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn dma_in_pop(self) -> DMA_IN_POP {
        unsafe { <DMA_IN_POP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn dma_out_link(self) -> DMA_OUT_LINK {
        unsafe { <DMA_OUT_LINK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn dma_in_link(self) -> DMA_IN_LINK {
        unsafe { <DMA_IN_LINK>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn state1(self) -> STATE1 {
        unsafe { <STATE1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn dma_out_eof_des_addr(self) -> DMA_OUT_EOF_DES_ADDR {
        unsafe { <DMA_OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn dma_in_suc_eof_des_addr(self) -> DMA_IN_SUC_EOF_DES_ADDR {
        unsafe { <DMA_IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn dma_in_err_eof_des_addr(self) -> DMA_IN_ERR_EOF_DES_ADDR {
        unsafe { <DMA_IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn dma_out_eof_bfr_des_addr(self) -> DMA_OUT_EOF_BFR_DES_ADDR {
        unsafe { <DMA_OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn dma_in_dscr(self) -> DMA_IN_DSCR {
        unsafe { <DMA_IN_DSCR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn dma_in_dscr_bf0(self) -> DMA_IN_DSCR_BF0 {
        unsafe { <DMA_IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn dma_in_dscr_bf1(self) -> DMA_IN_DSCR_BF1 {
        unsafe { <DMA_IN_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn dma_out_dscr(self) -> DMA_OUT_DSCR {
        unsafe { <DMA_OUT_DSCR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn dma_out_dscr_bf0(self) -> DMA_OUT_DSCR_BF0 {
        unsafe { <DMA_OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn dma_out_dscr_bf1(self) -> DMA_OUT_DSCR_BF1 {
        unsafe { <DMA_OUT_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn escape_conf(self) -> ESCAPE_CONF {
        unsafe { <ESCAPE_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn hung_conf(self) -> HUNG_CONF {
        unsafe { <HUNG_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn ack_num(self) -> ACK_NUM {
        unsafe { <ACK_NUM>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn rx_head(self) -> RX_HEAD {
        unsafe { <RX_HEAD>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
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
    #[doc = "0xb0..0xc0 - "]
    #[inline(always)]
    pub const fn esc_conf(self, n: usize) -> ESC_CONF {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <ESC_CONF>::from_ptr(self.ptr.wrapping_add(176 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xb0..0xc0 - "]
    #[inline(always)]
    pub fn esc_conf_iter(self) -> crate::ArrayIter<ESC_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(176), 4, 4) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn pkt_thres(self) -> PKT_THRES {
        unsafe { <PKT_THRES>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Read-write, reset value `0x0037_0100`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = ""]
pub mod conf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-only, reset value `0x02`. Fields: [`R`](dma_out_status::R)."]
pub type DMA_OUT_STATUS = crate::Reg<dma_out_status::DMA_OUT_STATUS_SPEC>;
#[doc = ""]
pub mod dma_out_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_out_push::R), [`W`](dma_out_push::W)."]
pub type DMA_OUT_PUSH = crate::Reg<dma_out_push::DMA_OUT_PUSH_SPEC>;
#[doc = ""]
pub mod dma_out_push;
#[doc = "Read-only, reset value `0x02`. Fields: [`R`](dma_in_status::R)."]
pub type DMA_IN_STATUS = crate::Reg<dma_in_status::DMA_IN_STATUS_SPEC>;
#[doc = ""]
pub mod dma_in_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_in_pop::R), [`W`](dma_in_pop::W)."]
pub type DMA_IN_POP = crate::Reg<dma_in_pop::DMA_IN_POP_SPEC>;
#[doc = ""]
pub mod dma_in_pop;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_out_link::R), [`W`](dma_out_link::W)."]
pub type DMA_OUT_LINK = crate::Reg<dma_out_link::DMA_OUT_LINK_SPEC>;
#[doc = ""]
pub mod dma_out_link;
#[doc = "Read-write, reset value `0x0010_0000`. Fields: [`R`](dma_in_link::R), [`W`](dma_in_link::W)."]
pub type DMA_IN_LINK = crate::Reg<dma_in_link::DMA_IN_LINK_SPEC>;
#[doc = ""]
pub mod dma_in_link;
#[doc = "Read-write, reset value `0x33`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = ""]
pub mod conf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](state0::R)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = ""]
pub mod state0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](state1::R)."]
pub type STATE1 = crate::Reg<state1::STATE1_SPEC>;
#[doc = ""]
pub mod state1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_out_eof_des_addr::R)."]
pub type DMA_OUT_EOF_DES_ADDR = crate::Reg<dma_out_eof_des_addr::DMA_OUT_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod dma_out_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_in_suc_eof_des_addr::R)."]
pub type DMA_IN_SUC_EOF_DES_ADDR =
    crate::Reg<dma_in_suc_eof_des_addr::DMA_IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod dma_in_suc_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_in_err_eof_des_addr::R)."]
pub type DMA_IN_ERR_EOF_DES_ADDR =
    crate::Reg<dma_in_err_eof_des_addr::DMA_IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod dma_in_err_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_out_eof_bfr_des_addr::R)."]
pub type DMA_OUT_EOF_BFR_DES_ADDR =
    crate::Reg<dma_out_eof_bfr_des_addr::DMA_OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = ""]
pub mod dma_out_eof_bfr_des_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = ""]
pub mod ahb_test;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_in_dscr::R)."]
pub type DMA_IN_DSCR = crate::Reg<dma_in_dscr::DMA_IN_DSCR_SPEC>;
#[doc = ""]
pub mod dma_in_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_in_dscr_bf0::R)."]
pub type DMA_IN_DSCR_BF0 = crate::Reg<dma_in_dscr_bf0::DMA_IN_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod dma_in_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_in_dscr_bf1::R)."]
pub type DMA_IN_DSCR_BF1 = crate::Reg<dma_in_dscr_bf1::DMA_IN_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod dma_in_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_out_dscr::R)."]
pub type DMA_OUT_DSCR = crate::Reg<dma_out_dscr::DMA_OUT_DSCR_SPEC>;
#[doc = ""]
pub mod dma_out_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_out_dscr_bf0::R)."]
pub type DMA_OUT_DSCR_BF0 = crate::Reg<dma_out_dscr_bf0::DMA_OUT_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod dma_out_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_out_dscr_bf1::R)."]
pub type DMA_OUT_DSCR_BF1 = crate::Reg<dma_out_dscr_bf1::DMA_OUT_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod dma_out_dscr_bf1;
#[doc = "Read-write, reset value `0x33`. Fields: [`R`](escape_conf::R), [`W`](escape_conf::W)."]
pub type ESCAPE_CONF = crate::Reg<escape_conf::ESCAPE_CONF_SPEC>;
#[doc = ""]
pub mod escape_conf;
#[doc = "Read-write, reset value `0x0081_0810`. Fields: [`R`](hung_conf::R), [`W`](hung_conf::W)."]
pub type HUNG_CONF = crate::Reg<hung_conf::HUNG_CONF_SPEC>;
#[doc = ""]
pub mod hung_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ack_num::R), [`W`](ack_num::W)."]
pub type ACK_NUM = crate::Reg<ack_num::ACK_NUM_SPEC>;
#[doc = ""]
pub mod ack_num;
#[doc = "Read-only, reset value `0`. Fields: [`R`](rx_head::R)."]
pub type RX_HEAD = crate::Reg<rx_head::RX_HEAD_SPEC>;
#[doc = ""]
pub mod rx_head;
#[doc = "Read-write, reset value `0`. Fields: [`R`](quick_sent::R), [`W`](quick_sent::W)."]
pub type QUICK_SENT = crate::Reg<quick_sent::QUICK_SENT_SPEC>;
#[doc = ""]
pub mod quick_sent;
#[doc = "Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
pub use self::q::Q;
#[doc = r"Cluster"]
#[doc = "Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
pub mod q;
#[doc = "Read-write, reset value `0x00dc_dbc0`. Fields: [`R`](esc_conf::R), [`W`](esc_conf::W)."]
pub type ESC_CONF = crate::Reg<esc_conf::ESC_CONF_SPEC>;
#[doc = ""]
pub mod esc_conf;
#[doc = "Read-write, reset value `0x80`. Fields: [`R`](pkt_thres::R), [`W`](pkt_thres::W)."]
pub type PKT_THRES = crate::Reg<pkt_thres::PKT_THRES_SPEC>;
#[doc = ""]
pub mod pkt_thres;
pub use crate::apb_ctrl::{date, DATE};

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
    pub const fn _0int_raw(self) -> _0INT_RAW {
        unsafe { <_0INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn _0int_st(self) -> _0INT_ST {
        unsafe { <_0INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn _0int_ena(self) -> _0INT_ENA {
        unsafe { <_0INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn _0int_clr(self) -> _0INT_CLR {
        unsafe { <_0INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn _1int_raw(self) -> _1INT_RAW {
        unsafe { <_1INT_RAW>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn _1int_st(self) -> _1INT_ST {
        unsafe { <_1INT_ST>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn _1int_ena(self) -> _1INT_ENA {
        unsafe { <_1INT_ENA>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn _1int_clr(self) -> _1INT_CLR {
        unsafe { <_1INT_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn rx_status(self) -> RX_STATUS {
        unsafe { <RX_STATUS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn _0rxfifo_push(self) -> _0RXFIFO_PUSH {
        unsafe { <_0RXFIFO_PUSH>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn _1rxfifo_push(self) -> _1RXFIFO_PUSH {
        unsafe { <_1RXFIFO_PUSH>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn tx_status(self) -> TX_STATUS {
        unsafe { <TX_STATUS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn _0txfifo_pop(self) -> _0TXFIFO_POP {
        unsafe { <_0TXFIFO_POP>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn _1txfifo_pop(self) -> _1TXFIFO_POP {
        unsafe { <_1TXFIFO_POP>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn _0rx_link(self) -> _0RX_LINK {
        unsafe { <_0RX_LINK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn _0tx_link(self) -> _0TX_LINK {
        unsafe { <_0TX_LINK>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn _1rx_link(self) -> _1RX_LINK {
        unsafe { <_1RX_LINK>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn _1tx_link(self) -> _1TX_LINK {
        unsafe { <_1TX_LINK>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn intvec_tohost(self) -> INTVEC_TOHOST {
        unsafe { <INTVEC_TOHOST>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn _0token0(self) -> _0TOKEN0 {
        unsafe { <_0TOKEN0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn _0token1(self) -> _0TOKEN1 {
        unsafe { <_0TOKEN1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn _1token0(self) -> _1TOKEN0 {
        unsafe { <_1TOKEN0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn _1token1(self) -> _1TOKEN1 {
        unsafe { <_1TOKEN1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn _0_state0(self) -> _0_STATE0 {
        unsafe { <_0_STATE0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn _0_state1(self) -> _0_STATE1 {
        unsafe { <_0_STATE1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn _1_state0(self) -> _1_STATE0 {
        unsafe { <_1_STATE0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn _1_state1(self) -> _1_STATE1 {
        unsafe { <_1_STATE1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn bridge_conf(self) -> BRIDGE_CONF {
        unsafe { <BRIDGE_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn _0_to_eof_des_addr(self) -> _0_TO_EOF_DES_ADDR {
        unsafe { <_0_TO_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn _0_tx_eof_des_addr(self) -> _0_TX_EOF_DES_ADDR {
        unsafe { <_0_TX_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn _0_to_eof_bfr_des_addr(self) -> _0_TO_EOF_BFR_DES_ADDR {
        unsafe { <_0_TO_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn _1_to_eof_des_addr(self) -> _1_TO_EOF_DES_ADDR {
        unsafe { <_1_TO_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn _1_tx_eof_des_addr(self) -> _1_TX_EOF_DES_ADDR {
        unsafe { <_1_TX_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn _1_to_eof_bfr_des_addr(self) -> _1_TO_EOF_BFR_DES_ADDR {
        unsafe { <_1_TO_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn sdio_st(self) -> SDIO_ST {
        unsafe { <SDIO_ST>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn rx_dscr_conf(self) -> RX_DSCR_CONF {
        unsafe { <RX_DSCR_CONF>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn _0_txlink_dscr(self) -> _0_TXLINK_DSCR {
        unsafe { <_0_TXLINK_DSCR>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn _0_txlink_dscr_bf0(self) -> _0_TXLINK_DSCR_BF0 {
        unsafe { <_0_TXLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn _0_txlink_dscr_bf1(self) -> _0_TXLINK_DSCR_BF1 {
        unsafe { <_0_TXLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn _0_rxlink_dscr(self) -> _0_RXLINK_DSCR {
        unsafe { <_0_RXLINK_DSCR>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn _0_rxlink_dscr_bf0(self) -> _0_RXLINK_DSCR_BF0 {
        unsafe { <_0_RXLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn _0_rxlink_dscr_bf1(self) -> _0_RXLINK_DSCR_BF1 {
        unsafe { <_0_RXLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn _1_txlink_dscr(self) -> _1_TXLINK_DSCR {
        unsafe { <_1_TXLINK_DSCR>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn _1_txlink_dscr_bf0(self) -> _1_TXLINK_DSCR_BF0 {
        unsafe { <_1_TXLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn _1_txlink_dscr_bf1(self) -> _1_TXLINK_DSCR_BF1 {
        unsafe { <_1_TXLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn _1_rxlink_dscr(self) -> _1_RXLINK_DSCR {
        unsafe { <_1_RXLINK_DSCR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn _1_rxlink_dscr_bf0(self) -> _1_RXLINK_DSCR_BF0 {
        unsafe { <_1_RXLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn _1_rxlink_dscr_bf1(self) -> _1_RXLINK_DSCR_BF1 {
        unsafe { <_1_RXLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn _0_tx_erreof_des_addr(self) -> _0_TX_ERREOF_DES_ADDR {
        unsafe { <_0_TX_ERREOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - "]
    #[inline(always)]
    pub const fn _1_tx_erreof_des_addr(self) -> _1_TX_ERREOF_DES_ADDR {
        unsafe { <_1_TX_ERREOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn token_lat(self) -> TOKEN_LAT {
        unsafe { <TOKEN_LAT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn tx_dscr_conf(self) -> TX_DSCR_CONF {
        unsafe { <TX_DSCR_CONF>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - "]
    #[inline(always)]
    pub const fn cmd_infor0(self) -> CMD_INFOR0 {
        unsafe { <CMD_INFOR0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - "]
    #[inline(always)]
    pub const fn cmd_infor1(self) -> CMD_INFOR1 {
        unsafe { <CMD_INFOR1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - "]
    #[inline(always)]
    pub const fn _0_len_conf(self) -> _0_LEN_CONF {
        unsafe { <_0_LEN_CONF>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - "]
    #[inline(always)]
    pub const fn _0_length(self) -> _0_LENGTH {
        unsafe { <_0_LENGTH>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - "]
    #[inline(always)]
    pub const fn _0_txpkt_h_dscr(self) -> _0_TXPKT_H_DSCR {
        unsafe { <_0_TXPKT_H_DSCR>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn _0_txpkt_e_dscr(self) -> _0_TXPKT_E_DSCR {
        unsafe { <_0_TXPKT_E_DSCR>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - "]
    #[inline(always)]
    pub const fn _0_rxpkt_h_dscr(self) -> _0_RXPKT_H_DSCR {
        unsafe { <_0_RXPKT_H_DSCR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn _0_rxpkt_e_dscr(self) -> _0_RXPKT_E_DSCR {
        unsafe { <_0_RXPKT_E_DSCR>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn _0_txpktu_h_dscr(self) -> _0_TXPKTU_H_DSCR {
        unsafe { <_0_TXPKTU_H_DSCR>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn _0_txpktu_e_dscr(self) -> _0_TXPKTU_E_DSCR {
        unsafe { <_0_TXPKTU_E_DSCR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - "]
    #[inline(always)]
    pub const fn _0_rxpktu_h_dscr(self) -> _0_RXPKTU_H_DSCR {
        unsafe { <_0_RXPKTU_H_DSCR>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - "]
    #[inline(always)]
    pub const fn _0_rxpktu_e_dscr(self) -> _0_RXPKTU_E_DSCR {
        unsafe { <_0_RXPKTU_E_DSCR>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn seq_position(self) -> SEQ_POSITION {
        unsafe { <SEQ_POSITION>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn _0_dscr_rec_conf(self) -> _0_DSCR_REC_CONF {
        unsafe { <_0_DSCR_REC_CONF>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - "]
    #[inline(always)]
    pub const fn sdio_crc_st0(self) -> SDIO_CRC_ST0 {
        unsafe { <SDIO_CRC_ST0>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - "]
    #[inline(always)]
    pub const fn sdio_crc_st1(self) -> SDIO_CRC_ST1 {
        unsafe { <SDIO_CRC_ST1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - "]
    #[inline(always)]
    pub const fn _0_eof_start_des(self) -> _0_EOF_START_DES {
        unsafe { <_0_EOF_START_DES>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - "]
    #[inline(always)]
    pub const fn _0_push_dscr_addr(self) -> _0_PUSH_DSCR_ADDR {
        unsafe { <_0_PUSH_DSCR_ADDR>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - "]
    #[inline(always)]
    pub const fn _0_done_dscr_addr(self) -> _0_DONE_DSCR_ADDR {
        unsafe { <_0_DONE_DSCR_ADDR>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - "]
    #[inline(always)]
    pub const fn _0_sub_start_des(self) -> _0_SUB_START_DES {
        unsafe { <_0_SUB_START_DES>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - "]
    #[inline(always)]
    pub const fn _0_dscr_cnt(self) -> _0_DSCR_CNT {
        unsafe { <_0_DSCR_CNT>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - "]
    #[inline(always)]
    pub const fn _0_len_lim_conf(self) -> _0_LEN_LIM_CONF {
        unsafe { <_0_LEN_LIM_CONF>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - "]
    #[inline(always)]
    pub const fn _0int_st1(self) -> _0INT_ST1 {
        unsafe { <_0INT_ST1>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - "]
    #[inline(always)]
    pub const fn _0int_ena1(self) -> _0INT_ENA1 {
        unsafe { <_0INT_ENA1>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - "]
    #[inline(always)]
    pub const fn _1int_st1(self) -> _1INT_ST1 {
        unsafe { <_1INT_ST1>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - "]
    #[inline(always)]
    pub const fn _1int_ena1(self) -> _1INT_ENA1 {
        unsafe { <_1INT_ENA1>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x1f8 - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - "]
    #[inline(always)]
    pub const fn id(self) -> ID {
        unsafe { <ID>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Read-write, reset value `0xff3c_ff30`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = ""]
pub mod conf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0int_raw::R)."]
pub type _0INT_RAW = crate::Reg<_0int_raw::_0INT_RAW_SPEC>;
#[doc = ""]
pub mod _0int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0int_st::R)."]
pub type _0INT_ST = crate::Reg<_0int_st::_0INT_ST_SPEC>;
#[doc = ""]
pub mod _0int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0int_ena::R), [`W`](_0int_ena::W)."]
pub type _0INT_ENA = crate::Reg<_0int_ena::_0INT_ENA_SPEC>;
#[doc = ""]
pub mod _0int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](_0int_clr::W)."]
pub type _0INT_CLR = crate::Reg<_0int_clr::_0INT_CLR_SPEC>;
#[doc = ""]
pub mod _0int_clr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1int_raw::R)."]
pub type _1INT_RAW = crate::Reg<_1int_raw::_1INT_RAW_SPEC>;
#[doc = ""]
pub mod _1int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1int_st::R)."]
pub type _1INT_ST = crate::Reg<_1int_st::_1INT_ST_SPEC>;
#[doc = ""]
pub mod _1int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1int_ena::R), [`W`](_1int_ena::W)."]
pub type _1INT_ENA = crate::Reg<_1int_ena::_1INT_ENA_SPEC>;
#[doc = ""]
pub mod _1int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](_1int_clr::W)."]
pub type _1INT_CLR = crate::Reg<_1int_clr::_1INT_CLR_SPEC>;
#[doc = ""]
pub mod _1int_clr;
#[doc = "Read-only, reset value `0x0002_0002`. Fields: [`R`](rx_status::R)."]
pub type RX_STATUS = crate::Reg<rx_status::RX_STATUS_SPEC>;
#[doc = ""]
pub mod rx_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0rxfifo_push::R), [`W`](_0rxfifo_push::W)."]
pub type _0RXFIFO_PUSH = crate::Reg<_0rxfifo_push::_0RXFIFO_PUSH_SPEC>;
#[doc = ""]
pub mod _0rxfifo_push;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1rxfifo_push::R), [`W`](_1rxfifo_push::W)."]
pub type _1RXFIFO_PUSH = crate::Reg<_1rxfifo_push::_1RXFIFO_PUSH_SPEC>;
#[doc = ""]
pub mod _1rxfifo_push;
#[doc = "Read-only, reset value `0x0002_0002`. Fields: [`R`](tx_status::R)."]
pub type TX_STATUS = crate::Reg<tx_status::TX_STATUS_SPEC>;
#[doc = ""]
pub mod tx_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0txfifo_pop::R), [`W`](_0txfifo_pop::W)."]
pub type _0TXFIFO_POP = crate::Reg<_0txfifo_pop::_0TXFIFO_POP_SPEC>;
#[doc = ""]
pub mod _0txfifo_pop;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1txfifo_pop::R), [`W`](_1txfifo_pop::W)."]
pub type _1TXFIFO_POP = crate::Reg<_1txfifo_pop::_1TXFIFO_POP_SPEC>;
#[doc = ""]
pub mod _1txfifo_pop;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0rx_link::R), [`W`](_0rx_link::W)."]
pub type _0RX_LINK = crate::Reg<_0rx_link::_0RX_LINK_SPEC>;
#[doc = ""]
pub mod _0rx_link;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0tx_link::R), [`W`](_0tx_link::W)."]
pub type _0TX_LINK = crate::Reg<_0tx_link::_0TX_LINK_SPEC>;
#[doc = ""]
pub mod _0tx_link;
#[doc = "Read-write, reset value `0x0010_0000`. Fields: [`R`](_1rx_link::R), [`W`](_1rx_link::W)."]
pub type _1RX_LINK = crate::Reg<_1rx_link::_1RX_LINK_SPEC>;
#[doc = ""]
pub mod _1rx_link;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1tx_link::R), [`W`](_1tx_link::W)."]
pub type _1TX_LINK = crate::Reg<_1tx_link::_1TX_LINK_SPEC>;
#[doc = ""]
pub mod _1tx_link;
#[doc = "Write-only, reset value `0`. Fields: [`W`](intvec_tohost::W)."]
pub type INTVEC_TOHOST = crate::Reg<intvec_tohost::INTVEC_TOHOST_SPEC>;
#[doc = ""]
pub mod intvec_tohost;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0token0::R), [`W`](_0token0::W)."]
pub type _0TOKEN0 = crate::Reg<_0token0::_0TOKEN0_SPEC>;
#[doc = ""]
pub mod _0token0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0token1::R), [`W`](_0token1::W)."]
pub type _0TOKEN1 = crate::Reg<_0token1::_0TOKEN1_SPEC>;
#[doc = ""]
pub mod _0token1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1token0::R), [`W`](_1token0::W)."]
pub type _1TOKEN0 = crate::Reg<_1token0::_1TOKEN0_SPEC>;
#[doc = ""]
pub mod _1token0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1token1::R), [`W`](_1token1::W)."]
pub type _1TOKEN1 = crate::Reg<_1token1::_1TOKEN1_SPEC>;
#[doc = ""]
pub mod _1token1;
#[doc = "Read-write, reset value `0x0030_0078`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = ""]
pub mod conf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_state0::R)."]
pub type _0_STATE0 = crate::Reg<_0_state0::_0_STATE0_SPEC>;
#[doc = ""]
pub mod _0_state0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_state1::R)."]
pub type _0_STATE1 = crate::Reg<_0_state1::_0_STATE1_SPEC>;
#[doc = ""]
pub mod _0_state1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_state0::R)."]
pub type _1_STATE0 = crate::Reg<_1_state0::_1_STATE0_SPEC>;
#[doc = ""]
pub mod _1_state0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_state1::R)."]
pub type _1_STATE1 = crate::Reg<_1_state1::_1_STATE1_SPEC>;
#[doc = ""]
pub mod _1_state1;
#[doc = "Read-write, reset value `0x000a_7720`. Fields: [`R`](bridge_conf::R), [`W`](bridge_conf::W)."]
pub type BRIDGE_CONF = crate::Reg<bridge_conf::BRIDGE_CONF_SPEC>;
#[doc = ""]
pub mod bridge_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_to_eof_des_addr::R)."]
pub type _0_TO_EOF_DES_ADDR = crate::Reg<_0_to_eof_des_addr::_0_TO_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _0_to_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_tx_eof_des_addr::R)."]
pub type _0_TX_EOF_DES_ADDR = crate::Reg<_0_tx_eof_des_addr::_0_TX_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _0_tx_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_to_eof_bfr_des_addr::R)."]
pub type _0_TO_EOF_BFR_DES_ADDR = crate::Reg<_0_to_eof_bfr_des_addr::_0_TO_EOF_BFR_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _0_to_eof_bfr_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_to_eof_des_addr::R)."]
pub type _1_TO_EOF_DES_ADDR = crate::Reg<_1_to_eof_des_addr::_1_TO_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _1_to_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_tx_eof_des_addr::R)."]
pub type _1_TX_EOF_DES_ADDR = crate::Reg<_1_tx_eof_des_addr::_1_TX_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _1_tx_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_to_eof_bfr_des_addr::R)."]
pub type _1_TO_EOF_BFR_DES_ADDR = crate::Reg<_1_to_eof_bfr_des_addr::_1_TO_EOF_BFR_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _1_to_eof_bfr_des_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = ""]
pub mod ahb_test;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sdio_st::R)."]
pub type SDIO_ST = crate::Reg<sdio_st::SDIO_ST_SPEC>;
#[doc = ""]
pub mod sdio_st;
#[doc = "Read-write, reset value `0x101b_101a`. Fields: [`R`](rx_dscr_conf::R), [`W`](rx_dscr_conf::W)."]
pub type RX_DSCR_CONF = crate::Reg<rx_dscr_conf::RX_DSCR_CONF_SPEC>;
#[doc = ""]
pub mod rx_dscr_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_txlink_dscr::R)."]
pub type _0_TXLINK_DSCR = crate::Reg<_0_txlink_dscr::_0_TXLINK_DSCR_SPEC>;
#[doc = ""]
pub mod _0_txlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_txlink_dscr_bf0::R)."]
pub type _0_TXLINK_DSCR_BF0 = crate::Reg<_0_txlink_dscr_bf0::_0_TXLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod _0_txlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_txlink_dscr_bf1::R)."]
pub type _0_TXLINK_DSCR_BF1 = crate::Reg<_0_txlink_dscr_bf1::_0_TXLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod _0_txlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_rxlink_dscr::R)."]
pub type _0_RXLINK_DSCR = crate::Reg<_0_rxlink_dscr::_0_RXLINK_DSCR_SPEC>;
#[doc = ""]
pub mod _0_rxlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_rxlink_dscr_bf0::R)."]
pub type _0_RXLINK_DSCR_BF0 = crate::Reg<_0_rxlink_dscr_bf0::_0_RXLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod _0_rxlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_rxlink_dscr_bf1::R)."]
pub type _0_RXLINK_DSCR_BF1 = crate::Reg<_0_rxlink_dscr_bf1::_0_RXLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod _0_rxlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_txlink_dscr::R)."]
pub type _1_TXLINK_DSCR = crate::Reg<_1_txlink_dscr::_1_TXLINK_DSCR_SPEC>;
#[doc = ""]
pub mod _1_txlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_txlink_dscr_bf0::R)."]
pub type _1_TXLINK_DSCR_BF0 = crate::Reg<_1_txlink_dscr_bf0::_1_TXLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod _1_txlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_txlink_dscr_bf1::R)."]
pub type _1_TXLINK_DSCR_BF1 = crate::Reg<_1_txlink_dscr_bf1::_1_TXLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod _1_txlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_rxlink_dscr::R)."]
pub type _1_RXLINK_DSCR = crate::Reg<_1_rxlink_dscr::_1_RXLINK_DSCR_SPEC>;
#[doc = ""]
pub mod _1_rxlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_rxlink_dscr_bf0::R)."]
pub type _1_RXLINK_DSCR_BF0 = crate::Reg<_1_rxlink_dscr_bf0::_1_RXLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod _1_rxlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_rxlink_dscr_bf1::R)."]
pub type _1_RXLINK_DSCR_BF1 = crate::Reg<_1_rxlink_dscr_bf1::_1_RXLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod _1_rxlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_tx_erreof_des_addr::R)."]
pub type _0_TX_ERREOF_DES_ADDR = crate::Reg<_0_tx_erreof_des_addr::_0_TX_ERREOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _0_tx_erreof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1_tx_erreof_des_addr::R)."]
pub type _1_TX_ERREOF_DES_ADDR = crate::Reg<_1_tx_erreof_des_addr::_1_TX_ERREOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod _1_tx_erreof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](token_lat::R)."]
pub type TOKEN_LAT = crate::Reg<token_lat::TOKEN_LAT_SPEC>;
#[doc = ""]
pub mod token_lat;
#[doc = "Read-write, reset value `0x80`. Fields: [`R`](tx_dscr_conf::R), [`W`](tx_dscr_conf::W)."]
pub type TX_DSCR_CONF = crate::Reg<tx_dscr_conf::TX_DSCR_CONF_SPEC>;
#[doc = ""]
pub mod tx_dscr_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](cmd_infor0::R)."]
pub type CMD_INFOR0 = crate::Reg<cmd_infor0::CMD_INFOR0_SPEC>;
#[doc = ""]
pub mod cmd_infor0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](cmd_infor1::R)."]
pub type CMD_INFOR1 = crate::Reg<cmd_infor1::CMD_INFOR1_SPEC>;
#[doc = ""]
pub mod cmd_infor1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0_len_conf::R), [`W`](_0_len_conf::W)."]
pub type _0_LEN_CONF = crate::Reg<_0_len_conf::_0_LEN_CONF_SPEC>;
#[doc = ""]
pub mod _0_len_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_length::R)."]
pub type _0_LENGTH = crate::Reg<_0_length::_0_LENGTH_SPEC>;
#[doc = ""]
pub mod _0_length;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0_txpkt_h_dscr::R), [`W`](_0_txpkt_h_dscr::W)."]
pub type _0_TXPKT_H_DSCR = crate::Reg<_0_txpkt_h_dscr::_0_TXPKT_H_DSCR_SPEC>;
#[doc = ""]
pub mod _0_txpkt_h_dscr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0_txpkt_e_dscr::R), [`W`](_0_txpkt_e_dscr::W)."]
pub type _0_TXPKT_E_DSCR = crate::Reg<_0_txpkt_e_dscr::_0_TXPKT_E_DSCR_SPEC>;
#[doc = ""]
pub mod _0_txpkt_e_dscr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0_rxpkt_h_dscr::R), [`W`](_0_rxpkt_h_dscr::W)."]
pub type _0_RXPKT_H_DSCR = crate::Reg<_0_rxpkt_h_dscr::_0_RXPKT_H_DSCR_SPEC>;
#[doc = ""]
pub mod _0_rxpkt_h_dscr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0_rxpkt_e_dscr::R), [`W`](_0_rxpkt_e_dscr::W)."]
pub type _0_RXPKT_E_DSCR = crate::Reg<_0_rxpkt_e_dscr::_0_RXPKT_E_DSCR_SPEC>;
#[doc = ""]
pub mod _0_rxpkt_e_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_txpktu_h_dscr::R)."]
pub type _0_TXPKTU_H_DSCR = crate::Reg<_0_txpktu_h_dscr::_0_TXPKTU_H_DSCR_SPEC>;
#[doc = ""]
pub mod _0_txpktu_h_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_txpktu_e_dscr::R)."]
pub type _0_TXPKTU_E_DSCR = crate::Reg<_0_txpktu_e_dscr::_0_TXPKTU_E_DSCR_SPEC>;
#[doc = ""]
pub mod _0_txpktu_e_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_rxpktu_h_dscr::R)."]
pub type _0_RXPKTU_H_DSCR = crate::Reg<_0_rxpktu_h_dscr::_0_RXPKTU_H_DSCR_SPEC>;
#[doc = ""]
pub mod _0_rxpktu_h_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_rxpktu_e_dscr::R)."]
pub type _0_RXPKTU_E_DSCR = crate::Reg<_0_rxpktu_e_dscr::_0_RXPKTU_E_DSCR_SPEC>;
#[doc = ""]
pub mod _0_rxpktu_e_dscr;
#[doc = "Read-write, reset value `0x0509`. Fields: [`R`](seq_position::R), [`W`](seq_position::W)."]
pub type SEQ_POSITION = crate::Reg<seq_position::SEQ_POSITION_SPEC>;
#[doc = ""]
pub mod seq_position;
#[doc = "Read-write, reset value `0x03ff`. Fields: [`R`](_0_dscr_rec_conf::R), [`W`](_0_dscr_rec_conf::W)."]
pub type _0_DSCR_REC_CONF = crate::Reg<_0_dscr_rec_conf::_0_DSCR_REC_CONF_SPEC>;
#[doc = ""]
pub mod _0_dscr_rec_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sdio_crc_st0::R)."]
pub type SDIO_CRC_ST0 = crate::Reg<sdio_crc_st0::SDIO_CRC_ST0_SPEC>;
#[doc = ""]
pub mod sdio_crc_st0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sdio_crc_st1::R), [`W`](sdio_crc_st1::W)."]
pub type SDIO_CRC_ST1 = crate::Reg<sdio_crc_st1::SDIO_CRC_ST1_SPEC>;
#[doc = ""]
pub mod sdio_crc_st1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_eof_start_des::R)."]
pub type _0_EOF_START_DES = crate::Reg<_0_eof_start_des::_0_EOF_START_DES_SPEC>;
#[doc = ""]
pub mod _0_eof_start_des;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_push_dscr_addr::R)."]
pub type _0_PUSH_DSCR_ADDR = crate::Reg<_0_push_dscr_addr::_0_PUSH_DSCR_ADDR_SPEC>;
#[doc = ""]
pub mod _0_push_dscr_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_done_dscr_addr::R)."]
pub type _0_DONE_DSCR_ADDR = crate::Reg<_0_done_dscr_addr::_0_DONE_DSCR_ADDR_SPEC>;
#[doc = ""]
pub mod _0_done_dscr_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_sub_start_des::R)."]
pub type _0_SUB_START_DES = crate::Reg<_0_sub_start_des::_0_SUB_START_DES_SPEC>;
#[doc = ""]
pub mod _0_sub_start_des;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0_dscr_cnt::R)."]
pub type _0_DSCR_CNT = crate::Reg<_0_dscr_cnt::_0_DSCR_CNT_SPEC>;
#[doc = ""]
pub mod _0_dscr_cnt;
#[doc = "Read-write, reset value `0x5400`. Fields: [`R`](_0_len_lim_conf::R), [`W`](_0_len_lim_conf::W)."]
pub type _0_LEN_LIM_CONF = crate::Reg<_0_len_lim_conf::_0_LEN_LIM_CONF_SPEC>;
#[doc = ""]
pub mod _0_len_lim_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_0int_st1::R)."]
pub type _0INT_ST1 = crate::Reg<_0int_st1::_0INT_ST1_SPEC>;
#[doc = ""]
pub mod _0int_st1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_0int_ena1::R), [`W`](_0int_ena1::W)."]
pub type _0INT_ENA1 = crate::Reg<_0int_ena1::_0INT_ENA1_SPEC>;
#[doc = ""]
pub mod _0int_ena1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](_1int_st1::R)."]
pub type _1INT_ST1 = crate::Reg<_1int_st1::_1INT_ST1_SPEC>;
#[doc = ""]
pub mod _1int_st1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](_1int_ena1::R), [`W`](_1int_ena1::W)."]
pub type _1INT_ENA1 = crate::Reg<_1int_ena1::_1INT_ENA1_SPEC>;
#[doc = ""]
pub mod _1int_ena1;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "Read-write, reset value `0x0100`. Fields: [`R`](id::R), [`W`](id::W)."]
pub type ID = crate::Reg<id::ID_SPEC>;
#[doc = ""]
pub mod id;

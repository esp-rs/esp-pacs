#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_LINK_ADDR_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DONE_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, RX_CH_ARB_WEIGH_CH?, RX_ARB_WEIGH_OPT_DIR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DONE_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, TX_CH_ARB_WEIGH_CH?, TX_ARB_WEIGH_OPT_DIR_CH?"]
pub struct CH {
    ptr: *mut u8,
}
unsafe impl Send for CH {}
unsafe impl crate::FromPtr for CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CH {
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
    #[doc = "0x00 - Configuration register 0 of RX channel 0"]
    #[inline(always)]
    pub const fn in_conf0(self) -> IN_CONF0 {
        unsafe { <IN_CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configuration register 1 of RX channel 0"]
    #[inline(always)]
    pub const fn in_conf1(self) -> IN_CONF1 {
        unsafe { <IN_CONF1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Receive FIFO status of RX channel 0"]
    #[inline(always)]
    pub const fn infifo_status(self) -> INFIFO_STATUS {
        unsafe { <INFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Pop control register of RX channel 0"]
    #[inline(always)]
    pub const fn in_pop(self) -> IN_POP {
        unsafe { <IN_POP>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Linked list descriptor configuration and control register of RX channel 0"]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Link list descriptor address configuration of RX channel 0"]
    #[inline(always)]
    pub const fn in_link_addr(self) -> IN_LINK_ADDR {
        unsafe { <IN_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Receive status of RX channel 0"]
    #[inline(always)]
    pub const fn in_state(self) -> IN_STATE {
        unsafe { <IN_STATE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Receive descriptor address when EOF occurs on RX channel 0"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Receive descriptor address when errors occur of RX channel 0"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RX_done inlink descriptor address of RX channel 0"]
    #[inline(always)]
    pub const fn in_done_des_addr(self) -> IN_DONE_DES_ADDR {
        unsafe { <IN_DONE_DES_ADDR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Current receive descriptor address of RX channel 0"]
    #[inline(always)]
    pub const fn in_dscr(self) -> IN_DSCR {
        unsafe { <IN_DSCR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - The last receive descriptor address of RX channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf0(self) -> IN_DSCR_BF0 {
        unsafe { <IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - The second-to-last receive descriptor address of RX channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf1(self) -> IN_DSCR_BF1 {
        unsafe { <IN_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Priority register of RX channel 0"]
    #[inline(always)]
    pub const fn in_pri(self) -> IN_PRI {
        unsafe { <IN_PRI>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Peripheral selection register of RX channel 0"]
    #[inline(always)]
    pub const fn in_peri_sel(self) -> IN_PERI_SEL {
        unsafe { <IN_PERI_SEL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - RX channel 0 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn rx_ch_arb_weigh(self) -> RX_CH_ARB_WEIGH {
        unsafe { <RX_CH_ARB_WEIGH>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - RX channel 0 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn rx_arb_weigh_opt_dir(self) -> RX_ARB_WEIGH_OPT_DIR {
        unsafe { <RX_ARB_WEIGH_OPT_DIR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x80 - Configuration register 0 of TX channel 0"]
    #[inline(always)]
    pub const fn out_conf0(self) -> OUT_CONF0 {
        unsafe { <OUT_CONF0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Configuration register 1 of TX channel 0"]
    #[inline(always)]
    pub const fn out_conf1(self) -> OUT_CONF1 {
        unsafe { <OUT_CONF1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Transmit FIFO status of TX channel 0"]
    #[inline(always)]
    pub const fn outfifo_status(self) -> OUTFIFO_STATUS {
        unsafe { <OUTFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Push control register of TX channel 0"]
    #[inline(always)]
    pub const fn out_push(self) -> OUT_PUSH {
        unsafe { <OUT_PUSH>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Linked list descriptor configuration and control register of TX channel 0"]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Link list descriptor address configuration of TX channel 0"]
    #[inline(always)]
    pub const fn out_link_addr(self) -> OUT_LINK_ADDR {
        unsafe { <OUT_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Transmit status of TX channel 0"]
    #[inline(always)]
    pub const fn out_state(self) -> OUT_STATE {
        unsafe { <OUT_STATE>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Transmit descriptor address when EOF occurs on TX channel 0"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - The last transmit descriptor address when EOF occurs on TX channel 0"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - TX done outlink descriptor address of TX channel 0"]
    #[inline(always)]
    pub const fn out_done_des_addr(self) -> OUT_DONE_DES_ADDR {
        unsafe { <OUT_DONE_DES_ADDR>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Current transmit descriptor address of TX channel 0"]
    #[inline(always)]
    pub const fn out_dscr(self) -> OUT_DSCR {
        unsafe { <OUT_DSCR>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - The last transmit descriptor address of TX channel 0"]
    #[inline(always)]
    pub const fn out_dscr_bf0(self) -> OUT_DSCR_BF0 {
        unsafe { <OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - The second-to-last transmit descriptor address of TX channel 0"]
    #[inline(always)]
    pub const fn out_dscr_bf1(self) -> OUT_DSCR_BF1 {
        unsafe { <OUT_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Priority register of TX channel 0"]
    #[inline(always)]
    pub const fn out_pri(self) -> OUT_PRI {
        unsafe { <OUT_PRI>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Peripheral selection register of TX channel 0"]
    #[inline(always)]
    pub const fn out_peri_sel(self) -> OUT_PERI_SEL {
        unsafe { <OUT_PERI_SEL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - TX channel 0 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn tx_ch_arb_weigh(self) -> TX_CH_ARB_WEIGH {
        unsafe { <TX_CH_ARB_WEIGH>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - TX channel 0 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn tx_arb_weigh_opt_dir(self) -> TX_ARB_WEIGH_OPT_DIR {
        unsafe { <TX_ARB_WEIGH_OPT_DIR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
}
#[doc = "Configuration register 0 of RX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_conf0::R), [`W`](in_conf0::W)."]
pub type IN_CONF0 = crate::Reg<in_conf0::IN_CONF0_SPEC>;
#[doc = "Configuration register 0 of RX channel 0"]
pub mod in_conf0;
#[doc = "Configuration register 1 of RX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_conf1::R), [`W`](in_conf1::W)."]
pub type IN_CONF1 = crate::Reg<in_conf1::IN_CONF1_SPEC>;
#[doc = "Configuration register 1 of RX channel 0"]
pub mod in_conf1;
#[doc = "Receive FIFO status of RX channel 0\n\nRead-only, reset value `0x0780_0003`. Fields: [`R`](infifo_status::R)."]
pub type INFIFO_STATUS = crate::Reg<infifo_status::INFIFO_STATUS_SPEC>;
#[doc = "Receive FIFO status of RX channel 0"]
pub mod infifo_status;
#[doc = "Pop control register of RX channel 0\n\nRead-write, reset value `0x0800`. Fields: [`R`](in_pop::R), [`W`](in_pop::W)."]
pub type IN_POP = crate::Reg<in_pop::IN_POP_SPEC>;
#[doc = "Pop control register of RX channel 0"]
pub mod in_pop;
#[doc = "Linked list descriptor configuration and control register of RX channel 0\n\nRead-write, reset value `0x11`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "Linked list descriptor configuration and control register of RX channel 0"]
pub mod in_link;
#[doc = "Link list descriptor address configuration of RX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_link_addr::R), [`W`](in_link_addr::W)."]
pub type IN_LINK_ADDR = crate::Reg<in_link_addr::IN_LINK_ADDR_SPEC>;
#[doc = "Link list descriptor address configuration of RX channel 0"]
pub mod in_link_addr;
#[doc = "Receive status of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_state::R)."]
pub type IN_STATE = crate::Reg<in_state::IN_STATE_SPEC>;
#[doc = "Receive status of RX channel 0"]
pub mod in_state;
#[doc = "Receive descriptor address when EOF occurs on RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "Receive descriptor address when EOF occurs on RX channel 0"]
pub mod in_suc_eof_des_addr;
#[doc = "Receive descriptor address when errors occur of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "Receive descriptor address when errors occur of RX channel 0"]
pub mod in_err_eof_des_addr;
#[doc = "RX_done inlink descriptor address of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_done_des_addr::R)."]
pub type IN_DONE_DES_ADDR = crate::Reg<in_done_des_addr::IN_DONE_DES_ADDR_SPEC>;
#[doc = "RX_done inlink descriptor address of RX channel 0"]
pub mod in_done_des_addr;
#[doc = "Current receive descriptor address of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr::R)."]
pub type IN_DSCR = crate::Reg<in_dscr::IN_DSCR_SPEC>;
#[doc = "Current receive descriptor address of RX channel 0"]
pub mod in_dscr;
#[doc = "The last receive descriptor address of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf0::R)."]
pub type IN_DSCR_BF0 = crate::Reg<in_dscr_bf0::IN_DSCR_BF0_SPEC>;
#[doc = "The last receive descriptor address of RX channel 0"]
pub mod in_dscr_bf0;
#[doc = "The second-to-last receive descriptor address of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf1::R)."]
pub type IN_DSCR_BF1 = crate::Reg<in_dscr_bf1::IN_DSCR_BF1_SPEC>;
#[doc = "The second-to-last receive descriptor address of RX channel 0"]
pub mod in_dscr_bf1;
#[doc = "Priority register of RX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_pri::R), [`W`](in_pri::W)."]
pub type IN_PRI = crate::Reg<in_pri::IN_PRI_SPEC>;
#[doc = "Priority register of RX channel 0"]
pub mod in_pri;
#[doc = "Peripheral selection register of RX channel 0\n\nRead-write, reset value `0x3f`. Fields: [`R`](in_peri_sel::R), [`W`](in_peri_sel::W)."]
pub type IN_PERI_SEL = crate::Reg<in_peri_sel::IN_PERI_SEL_SPEC>;
#[doc = "Peripheral selection register of RX channel 0"]
pub mod in_peri_sel;
#[doc = "RX channel 0 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_ch_arb_weigh::R), [`W`](rx_ch_arb_weigh::W)."]
pub type RX_CH_ARB_WEIGH = crate::Reg<rx_ch_arb_weigh::RX_CH_ARB_WEIGH_SPEC>;
#[doc = "RX channel 0 arbitration weight configuration register"]
pub mod rx_ch_arb_weigh;
#[doc = "RX channel 0 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](rx_arb_weigh_opt_dir::R), [`W`](rx_arb_weigh_opt_dir::W)."]
pub type RX_ARB_WEIGH_OPT_DIR = crate::Reg<rx_arb_weigh_opt_dir::RX_ARB_WEIGH_OPT_DIR_SPEC>;
#[doc = "RX channel 0 weight arbitration optimization enable register"]
pub mod rx_arb_weigh_opt_dir;
#[doc = "Configuration register 0 of TX channel 0\n\nRead-write, reset value `0x08`. Fields: [`R`](out_conf0::R), [`W`](out_conf0::W)."]
pub type OUT_CONF0 = crate::Reg<out_conf0::OUT_CONF0_SPEC>;
#[doc = "Configuration register 0 of TX channel 0"]
pub mod out_conf0;
#[doc = "Configuration register 1 of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_conf1::R), [`W`](out_conf1::W)."]
pub type OUT_CONF1 = crate::Reg<out_conf1::OUT_CONF1_SPEC>;
#[doc = "Configuration register 1 of TX channel 0"]
pub mod out_conf1;
#[doc = "Transmit FIFO status of TX channel 0\n\nRead-only, reset value `0x0780_0002`. Fields: [`R`](outfifo_status::R)."]
pub type OUTFIFO_STATUS = crate::Reg<outfifo_status::OUTFIFO_STATUS_SPEC>;
#[doc = "Transmit FIFO status of TX channel 0"]
pub mod outfifo_status;
#[doc = "Push control register of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_push::R), [`W`](out_push::W)."]
pub type OUT_PUSH = crate::Reg<out_push::OUT_PUSH_SPEC>;
#[doc = "Push control register of TX channel 0"]
pub mod out_push;
#[doc = "Linked list descriptor configuration and control register of TX channel 0\n\nRead-write, reset value `0x08`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "Linked list descriptor configuration and control register of TX channel 0"]
pub mod out_link;
#[doc = "Link list descriptor address configuration of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_link_addr::R), [`W`](out_link_addr::W)."]
pub type OUT_LINK_ADDR = crate::Reg<out_link_addr::OUT_LINK_ADDR_SPEC>;
#[doc = "Link list descriptor address configuration of TX channel 0"]
pub mod out_link_addr;
#[doc = "Transmit status of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_state::R)."]
pub type OUT_STATE = crate::Reg<out_state::OUT_STATE_SPEC>;
#[doc = "Transmit status of TX channel 0"]
pub mod out_state;
#[doc = "Transmit descriptor address when EOF occurs on TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Transmit descriptor address when EOF occurs on TX channel 0"]
pub mod out_eof_des_addr;
#[doc = "The last transmit descriptor address when EOF occurs on TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "The last transmit descriptor address when EOF occurs on TX channel 0"]
pub mod out_eof_bfr_des_addr;
#[doc = "TX done outlink descriptor address of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_done_des_addr::R)."]
pub type OUT_DONE_DES_ADDR = crate::Reg<out_done_des_addr::OUT_DONE_DES_ADDR_SPEC>;
#[doc = "TX done outlink descriptor address of TX channel 0"]
pub mod out_done_des_addr;
#[doc = "Current transmit descriptor address of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr::R)."]
pub type OUT_DSCR = crate::Reg<out_dscr::OUT_DSCR_SPEC>;
#[doc = "Current transmit descriptor address of TX channel 0"]
pub mod out_dscr;
#[doc = "The last transmit descriptor address of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf0::R)."]
pub type OUT_DSCR_BF0 = crate::Reg<out_dscr_bf0::OUT_DSCR_BF0_SPEC>;
#[doc = "The last transmit descriptor address of TX channel 0"]
pub mod out_dscr_bf0;
#[doc = "The second-to-last transmit descriptor address of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf1::R)."]
pub type OUT_DSCR_BF1 = crate::Reg<out_dscr_bf1::OUT_DSCR_BF1_SPEC>;
#[doc = "The second-to-last transmit descriptor address of TX channel 0"]
pub mod out_dscr_bf1;
#[doc = "Priority register of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_pri::R), [`W`](out_pri::W)."]
pub type OUT_PRI = crate::Reg<out_pri::OUT_PRI_SPEC>;
#[doc = "Priority register of TX channel 0"]
pub mod out_pri;
#[doc = "Peripheral selection register of TX channel 0\n\nRead-write, reset value `0x3f`. Fields: [`R`](out_peri_sel::R), [`W`](out_peri_sel::W)."]
pub type OUT_PERI_SEL = crate::Reg<out_peri_sel::OUT_PERI_SEL_SPEC>;
#[doc = "Peripheral selection register of TX channel 0"]
pub mod out_peri_sel;
#[doc = "TX channel 0 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_ch_arb_weigh::R), [`W`](tx_ch_arb_weigh::W)."]
pub type TX_CH_ARB_WEIGH = crate::Reg<tx_ch_arb_weigh::TX_CH_ARB_WEIGH_SPEC>;
#[doc = "TX channel 0 arbitration weight configuration register"]
pub mod tx_ch_arb_weigh;
#[doc = "TX channel 0 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](tx_arb_weigh_opt_dir::R), [`W`](tx_arb_weigh_opt_dir::W)."]
pub type TX_ARB_WEIGH_OPT_DIR = crate::Reg<tx_arb_weigh_opt_dir::TX_ARB_WEIGH_OPT_DIR_SPEC>;
#[doc = "TX channel 0 weight arbitration optimization enable register"]
pub mod tx_arb_weigh_opt_dir;

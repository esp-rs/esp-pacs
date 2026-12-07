#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster IN_CH%s, containing IN_CONF0_CH\\[0-4\\], IN_INT_RAW_CH\\[0-4\\], IN_INT_ENA_CH\\[0-4\\], IN_INT_ST_CH\\[0-4\\], IN_INT_CLR_CH\\[0-4\\], INFIFO_STATUS_CH\\[0-4\\], IN_POP_CH\\[0-4\\], IN_LINK_CONF_CH\\[0-4\\], IN_LINK_ADDR_CH\\[0-4\\], IN_STATE_CH\\[0-4\\], IN_SUC_EOF_DES_ADDR_CH\\[0-4\\], IN_ERR_EOF_DES_ADDR_CH\\[0-4\\], IN_DSCR_CH\\[0-4\\], IN_DSCR_BF0_CH\\[0-4\\], IN_DSCR_BF1_CH\\[0-4\\], IN_ARB_CH\\[0-4\\], IN_RO_PD_CONF_CH\\[0-4\\], IN_ETM_CONF_CH\\[0-4\\], IN_FIFO_CNT_CH\\[0-4\\], IN_POP_DATA_CNT_CH\\[0-4\\], IN_XADDR_CH\\[0-4\\], IN_BUF_HB_RCV_CH\\[0-4\\]"]
pub struct IN_CH {
    ptr: *mut u8,
}
unsafe impl Send for IN_CH {}
unsafe impl crate::FromPtr for IN_CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl IN_CH {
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
    #[doc = "0x00 - RX CHx config0 register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RX CHx interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RX CHx interrupt ena register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RX CHx interrupt st register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RX CHx interrupt clr register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RX CHx INFIFO status register"]
    #[inline(always)]
    pub const fn fifo_status(self) -> FIFO_STATUS {
        unsafe { <FIFO_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RX CHx INFIFO pop register"]
    #[inline(always)]
    pub const fn pop(self) -> POP {
        unsafe { <POP>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RX CHx in_link dscr ctrl register"]
    #[inline(always)]
    pub const fn link_conf(self) -> LINK_CONF {
        unsafe { <LINK_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RX CHx in_link dscr addr register"]
    #[inline(always)]
    pub const fn link_addr(self) -> LINK_ADDR {
        unsafe { <LINK_ADDR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RX CHx state register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - RX CHx eof des addr register"]
    #[inline(always)]
    pub const fn suc_eof_des_addr(self) -> SUC_EOF_DES_ADDR {
        unsafe { <SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - RX CHx err eof des addr register"]
    #[inline(always)]
    pub const fn err_eof_des_addr(self) -> ERR_EOF_DES_ADDR {
        unsafe { <ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - RX CHx next dscr addr register"]
    #[inline(always)]
    pub const fn dscr(self) -> DSCR {
        unsafe { <DSCR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - RX CHx last dscr addr register"]
    #[inline(always)]
    pub const fn dscr_bf0(self) -> DSCR_BF0 {
        unsafe { <DSCR_BF0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - RX CHx second-to-last dscr addr register"]
    #[inline(always)]
    pub const fn dscr_bf1(self) -> DSCR_BF1 {
        unsafe { <DSCR_BF1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - RX CHx arb register"]
    #[inline(always)]
    pub const fn arb(self) -> ARB {
        unsafe { <ARB>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - RX CHx reorder power config register. Available on CH0"]
    #[inline(always)]
    pub const fn ro_pd_conf(self) -> RO_PD_CONF {
        unsafe { <RO_PD_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x6c - RX CHx ETM config register"]
    #[inline(always)]
    pub const fn etm_conf(self) -> ETM_CONF {
        unsafe { <ETM_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x80 - RX CHx fifo cnt register"]
    #[inline(always)]
    pub const fn fifo_cnt(self) -> FIFO_CNT {
        unsafe { <FIFO_CNT>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - RX CHx pop data cnt register"]
    #[inline(always)]
    pub const fn pop_data_cnt(self) -> POP_DATA_CNT {
        unsafe { <POP_DATA_CNT>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - RX CHx xaddr register"]
    #[inline(always)]
    pub const fn xaddr(self) -> XADDR {
        unsafe { <XADDR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - RX CH0 buf len hb rcv register"]
    #[inline(always)]
    pub const fn buf_hb_rcv(self) -> BUF_HB_RCV {
        unsafe { <BUF_HB_RCV>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
}
#[doc = "RX CHx config0 register\n\nRead-write, reset value `0`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "RX CHx config0 register"]
pub mod conf0;
#[doc = "RX CHx interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RX CHx interrupt raw register"]
pub mod int_raw;
#[doc = "RX CHx interrupt ena register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RX CHx interrupt ena register"]
pub mod int_ena;
#[doc = "RX CHx interrupt st register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RX CHx interrupt st register"]
pub mod int_st;
#[doc = "RX CHx interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RX CHx interrupt clr register"]
pub mod int_clr;
#[doc = "RX CHx INFIFO status register\n\nRead-only, reset value `0x0002_0082`. Fields: [`R`](fifo_status::R)."]
pub type FIFO_STATUS = crate::Reg<fifo_status::FIFO_STATUS_SPEC>;
#[doc = "RX CHx INFIFO status register"]
pub mod fifo_status;
#[doc = "RX CHx INFIFO pop register\n\nRead-write, reset value `0x0400`. Fields: [`R`](pop::R), [`W`](pop::W)."]
pub type POP = crate::Reg<pop::POP_SPEC>;
#[doc = "RX CHx INFIFO pop register"]
pub mod pop;
#[doc = "RX CHx in_link dscr ctrl register\n\nRead-write, reset value `0x0110_0000`. Fields: [`R`](link_conf::R), [`W`](link_conf::W)."]
pub type LINK_CONF = crate::Reg<link_conf::LINK_CONF_SPEC>;
#[doc = "RX CHx in_link dscr ctrl register"]
pub mod link_conf;
#[doc = "RX CHx in_link dscr addr register\n\nRead-write, reset value `0`. Fields: [`R`](link_addr::R), [`W`](link_addr::W)."]
pub type LINK_ADDR = crate::Reg<link_addr::LINK_ADDR_SPEC>;
#[doc = "RX CHx in_link dscr addr register"]
pub mod link_addr;
#[doc = "RX CHx state register\n\nRead-only, reset value `0x0080_0000`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "RX CHx state register"]
pub mod state;
#[doc = "RX CHx eof des addr register\n\nRead-only, reset value `0`. Fields: [`R`](suc_eof_des_addr::R)."]
pub type SUC_EOF_DES_ADDR = crate::Reg<suc_eof_des_addr::SUC_EOF_DES_ADDR_SPEC>;
#[doc = "RX CHx eof des addr register"]
pub mod suc_eof_des_addr;
#[doc = "RX CHx err eof des addr register\n\nRead-only, reset value `0`. Fields: [`R`](err_eof_des_addr::R)."]
pub type ERR_EOF_DES_ADDR = crate::Reg<err_eof_des_addr::ERR_EOF_DES_ADDR_SPEC>;
#[doc = "RX CHx err eof des addr register"]
pub mod err_eof_des_addr;
#[doc = "RX CHx next dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr::R)."]
pub type DSCR = crate::Reg<dscr::DSCR_SPEC>;
#[doc = "RX CHx next dscr addr register"]
pub mod dscr;
#[doc = "RX CHx last dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr_bf0::R)."]
pub type DSCR_BF0 = crate::Reg<dscr_bf0::DSCR_BF0_SPEC>;
#[doc = "RX CHx last dscr addr register"]
pub mod dscr_bf0;
#[doc = "RX CHx second-to-last dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr_bf1::R)."]
pub type DSCR_BF1 = crate::Reg<dscr_bf1::DSCR_BF1_SPEC>;
#[doc = "RX CHx second-to-last dscr addr register"]
pub mod dscr_bf1;
#[doc = "RX CHx arb register\n\nRead-write, reset value `0x51`. Fields: [`R`](arb::R), [`W`](arb::W)."]
pub type ARB = crate::Reg<arb::ARB_SPEC>;
#[doc = "RX CHx arb register"]
pub mod arb;
#[doc = "RX CHx reorder power config register. Available on CH0\n\nRead-write, reset value `0`. Fields: [`R`](ro_pd_conf::R), [`W`](ro_pd_conf::W)."]
pub type RO_PD_CONF = crate::Reg<ro_pd_conf::RO_PD_CONF_SPEC>;
#[doc = "RX CHx reorder power config register. Available on CH0"]
pub mod ro_pd_conf;
#[doc = "RX CHx ETM config register\n\nRead-write, reset value `0x04`. Fields: [`R`](etm_conf::R), [`W`](etm_conf::W)."]
pub type ETM_CONF = crate::Reg<etm_conf::ETM_CONF_SPEC>;
#[doc = "RX CHx ETM config register"]
pub mod etm_conf;
#[doc = "RX CHx fifo cnt register\n\nRead-only, reset value `0`. Fields: [`R`](fifo_cnt::R)."]
pub type FIFO_CNT = crate::Reg<fifo_cnt::FIFO_CNT_SPEC>;
#[doc = "RX CHx fifo cnt register"]
pub mod fifo_cnt;
#[doc = "RX CHx pop data cnt register\n\nRead-only, reset value `0x07`. Fields: [`R`](pop_data_cnt::R)."]
pub type POP_DATA_CNT = crate::Reg<pop_data_cnt::POP_DATA_CNT_SPEC>;
#[doc = "RX CHx pop data cnt register"]
pub mod pop_data_cnt;
#[doc = "RX CHx xaddr register\n\nRead-only, reset value `0`. Fields: [`R`](xaddr::R)."]
pub type XADDR = crate::Reg<xaddr::XADDR_SPEC>;
#[doc = "RX CHx xaddr register"]
pub mod xaddr;
#[doc = "RX CH0 buf len hb rcv register\n\nRead-only, reset value `0`. Fields: [`R`](buf_hb_rcv::R)."]
pub type BUF_HB_RCV = crate::Reg<buf_hb_rcv::BUF_HB_RCV_SPEC>;
#[doc = "RX CH0 buf len hb rcv register"]
pub mod buf_hb_rcv;

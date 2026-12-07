#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster OUT_CH%s, containing OUT_CONF0_CH?, OUT_INT_RAW_CH?, OUT_INT_ENA_CH?, OUT_INT_ST_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CONF_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_ARB_CH?, OUT_RO_STATUS_CH?, OUT_RO_PD_CONF_CH?, OUT_MODE_ENABLE_CH?, OUT_MODE_YUV_CH?, OUT_ETM_CONF_CH?, OUT_BUF_LEN_CH?, OUT_FIFO_BCNT_CH?, OUT_PUSH_BYTECNT_CH?, OUT_XADDR_CH?, OUT_BLOCK_BUF_LEN_CH?"]
pub struct OUT_CH {
    ptr: *mut u8,
}
unsafe impl Send for OUT_CH {}
unsafe impl crate::FromPtr for OUT_CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl OUT_CH {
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
    #[doc = "0x00 - TX CHx config0 register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TX CHx interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - TX CHx interrupt ena register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - TX CHx interrupt st register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - TX CHx interrupt clr register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - TX CHx outfifo status register"]
    #[inline(always)]
    pub const fn fifo_status(self) -> FIFO_STATUS {
        unsafe { <FIFO_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - TX CHx outfifo push register"]
    #[inline(always)]
    pub const fn push(self) -> PUSH {
        unsafe { <PUSH>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - TX CHx out_link dscr ctrl register"]
    #[inline(always)]
    pub const fn link_conf(self) -> LINK_CONF {
        unsafe { <LINK_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - TX CHx out_link dscr addr register"]
    #[inline(always)]
    pub const fn link_addr(self) -> LINK_ADDR {
        unsafe { <LINK_ADDR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - TX CHx state register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - TX CHx eof des addr register"]
    #[inline(always)]
    pub const fn eof_des_addr(self) -> EOF_DES_ADDR {
        unsafe { <EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - TX CHx next dscr addr register"]
    #[inline(always)]
    pub const fn dscr(self) -> DSCR {
        unsafe { <DSCR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - TX CHx last dscr addr register"]
    #[inline(always)]
    pub const fn dscr_bf0(self) -> DSCR_BF0 {
        unsafe { <DSCR_BF0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - TX CHx second-to-last dscr addr register"]
    #[inline(always)]
    pub const fn dscr_bf1(self) -> DSCR_BF1 {
        unsafe { <DSCR_BF1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3c - TX CHx arb register"]
    #[inline(always)]
    pub const fn arb(self) -> ARB {
        unsafe { <ARB>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - TX CHx reorder status register. Available on CH0"]
    #[inline(always)]
    pub const fn ro_status(self) -> RO_STATUS {
        unsafe { <RO_STATUS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - TX CHx reorder power config register. Available on CH0"]
    #[inline(always)]
    pub const fn ro_pd_conf(self) -> RO_PD_CONF {
        unsafe { <RO_PD_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x50 - TX CHx mode enable register. Available on CH0"]
    #[inline(always)]
    pub const fn mode_enable(self) -> MODE_ENABLE {
        unsafe { <MODE_ENABLE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - TX CHx test mode yuv value register. Available on CH0"]
    #[inline(always)]
    pub const fn mode_yuv(self) -> MODE_YUV {
        unsafe { <MODE_YUV>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x68 - TX CHx ETM config register"]
    #[inline(always)]
    pub const fn etm_conf(self) -> ETM_CONF {
        unsafe { <ETM_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70 - TX CHx buf len register"]
    #[inline(always)]
    pub const fn buf_len(self) -> BUF_LEN {
        unsafe { <BUF_LEN>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - TX CHx fifo byte cnt register"]
    #[inline(always)]
    pub const fn fifo_bcnt(self) -> FIFO_BCNT {
        unsafe { <FIFO_BCNT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - TX CHx push byte cnt register"]
    #[inline(always)]
    pub const fn push_bytecnt(self) -> PUSH_BYTECNT {
        unsafe { <PUSH_BYTECNT>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - TX CHx xaddr register"]
    #[inline(always)]
    pub const fn xaddr(self) -> XADDR {
        unsafe { <XADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - TX CHx block buf len register"]
    #[inline(always)]
    pub const fn block_buf_len(self) -> BLOCK_BUF_LEN {
        unsafe { <BLOCK_BUF_LEN>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "TX CHx config0 register\n\nRead-write, reset value `0x02`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "TX CHx config0 register"]
pub mod conf0;
#[doc = "TX CHx interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "TX CHx interrupt raw register"]
pub mod int_raw;
#[doc = "TX CHx interrupt ena register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "TX CHx interrupt ena register"]
pub mod int_ena;
#[doc = "TX CHx interrupt st register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "TX CHx interrupt st register"]
pub mod int_st;
#[doc = "TX CHx interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "TX CHx interrupt clr register"]
pub mod int_clr;
#[doc = "TX CHx outfifo status register\n\nRead-only, reset value `0x0002_0082`. Fields: [`R`](fifo_status::R)."]
pub type FIFO_STATUS = crate::Reg<fifo_status::FIFO_STATUS_SPEC>;
#[doc = "TX CHx outfifo status register"]
pub mod fifo_status;
#[doc = "TX CHx outfifo push register\n\nRead-write, reset value `0`. Fields: [`R`](push::R), [`W`](push::W)."]
pub type PUSH = crate::Reg<push::PUSH_SPEC>;
#[doc = "TX CHx outfifo push register"]
pub mod push;
#[doc = "TX CHx out_link dscr ctrl register\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](link_conf::R), [`W`](link_conf::W)."]
pub type LINK_CONF = crate::Reg<link_conf::LINK_CONF_SPEC>;
#[doc = "TX CHx out_link dscr ctrl register"]
pub mod link_conf;
#[doc = "TX CHx out_link dscr addr register\n\nRead-write, reset value `0`. Fields: [`R`](link_addr::R), [`W`](link_addr::W)."]
pub type LINK_ADDR = crate::Reg<link_addr::LINK_ADDR_SPEC>;
#[doc = "TX CHx out_link dscr addr register"]
pub mod link_addr;
#[doc = "TX CHx state register\n\nRead-only, reset value `0x0100_0000`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "TX CHx state register"]
pub mod state;
#[doc = "TX CHx eof des addr register\n\nRead-only, reset value `0`. Fields: [`R`](eof_des_addr::R)."]
pub type EOF_DES_ADDR = crate::Reg<eof_des_addr::EOF_DES_ADDR_SPEC>;
#[doc = "TX CHx eof des addr register"]
pub mod eof_des_addr;
#[doc = "TX CHx next dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr::R)."]
pub type DSCR = crate::Reg<dscr::DSCR_SPEC>;
#[doc = "TX CHx next dscr addr register"]
pub mod dscr;
#[doc = "TX CHx last dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr_bf0::R)."]
pub type DSCR_BF0 = crate::Reg<dscr_bf0::DSCR_BF0_SPEC>;
#[doc = "TX CHx last dscr addr register"]
pub mod dscr_bf0;
#[doc = "TX CHx second-to-last dscr addr register\n\nRead-only, reset value `0`. Fields: [`R`](dscr_bf1::R)."]
pub type DSCR_BF1 = crate::Reg<dscr_bf1::DSCR_BF1_SPEC>;
#[doc = "TX CHx second-to-last dscr addr register"]
pub mod dscr_bf1;
#[doc = "TX CHx arb register\n\nRead-write, reset value `0x11`. Fields: [`R`](arb::R), [`W`](arb::W)."]
pub type ARB = crate::Reg<arb::ARB_SPEC>;
#[doc = "TX CHx arb register"]
pub mod arb;
#[doc = "TX CHx reorder status register. Available on CH0\n\nRead-only, reset value `0x0800`. Fields: [`R`](ro_status::R)."]
pub type RO_STATUS = crate::Reg<ro_status::RO_STATUS_SPEC>;
#[doc = "TX CHx reorder status register. Available on CH0"]
pub mod ro_status;
#[doc = "TX CHx reorder power config register. Available on CH0\n\nRead-write, reset value `0x20`. Fields: [`R`](ro_pd_conf::R), [`W`](ro_pd_conf::W)."]
pub type RO_PD_CONF = crate::Reg<ro_pd_conf::RO_PD_CONF_SPEC>;
#[doc = "TX CHx reorder power config register. Available on CH0"]
pub mod ro_pd_conf;
#[doc = "TX CHx mode enable register. Available on CH0\n\nRead-write, reset value `0`. Fields: [`R`](mode_enable::R), [`W`](mode_enable::W)."]
pub type MODE_ENABLE = crate::Reg<mode_enable::MODE_ENABLE_SPEC>;
#[doc = "TX CHx mode enable register. Available on CH0"]
pub mod mode_enable;
#[doc = "TX CHx test mode yuv value register. Available on CH0\n\nRead-write, reset value `0`. Fields: [`R`](mode_yuv::R), [`W`](mode_yuv::W)."]
pub type MODE_YUV = crate::Reg<mode_yuv::MODE_YUV_SPEC>;
#[doc = "TX CHx test mode yuv value register. Available on CH0"]
pub mod mode_yuv;
#[doc = "TX CHx ETM config register\n\nRead-write, reset value `0x04`. Fields: [`R`](etm_conf::R), [`W`](etm_conf::W)."]
pub type ETM_CONF = crate::Reg<etm_conf::ETM_CONF_SPEC>;
#[doc = "TX CHx ETM config register"]
pub mod etm_conf;
#[doc = "TX CHx buf len register\n\nRead-only, reset value `0`. Fields: [`R`](buf_len::R)."]
pub type BUF_LEN = crate::Reg<buf_len::BUF_LEN_SPEC>;
#[doc = "TX CHx buf len register"]
pub mod buf_len;
#[doc = "TX CHx fifo byte cnt register\n\nRead-only, reset value `0`. Fields: [`R`](fifo_bcnt::R)."]
pub type FIFO_BCNT = crate::Reg<fifo_bcnt::FIFO_BCNT_SPEC>;
#[doc = "TX CHx fifo byte cnt register"]
pub mod fifo_bcnt;
#[doc = "TX CHx push byte cnt register\n\nRead-only, reset value `0xff`. Fields: [`R`](push_bytecnt::R)."]
pub type PUSH_BYTECNT = crate::Reg<push_bytecnt::PUSH_BYTECNT_SPEC>;
#[doc = "TX CHx push byte cnt register"]
pub mod push_bytecnt;
#[doc = "TX CHx xaddr register\n\nRead-only, reset value `0`. Fields: [`R`](xaddr::R)."]
pub type XADDR = crate::Reg<xaddr::XADDR_SPEC>;
#[doc = "TX CHx xaddr register"]
pub mod xaddr;
#[doc = "TX CHx block buf len register\n\nRead-only, reset value `0`. Fields: [`R`](block_buf_len::R)."]
pub type BLOCK_BUF_LEN = crate::Reg<block_buf_len::BLOCK_BUF_LEN_SPEC>;
#[doc = "TX CHx block buf len register"]
pub mod block_buf_len;

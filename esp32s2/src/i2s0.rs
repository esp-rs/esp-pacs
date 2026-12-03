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
    #[doc = "0x08 - I2S configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - I2S timing register"]
    #[inline(always)]
    pub const fn timing(self) -> TIMING {
        unsafe { <TIMING>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - I2S FIFO configuration register"]
    #[inline(always)]
    pub const fn fifo_conf(self) -> FIFO_CONF {
        unsafe { <FIFO_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - I2S DMA RX EOF data length"]
    #[inline(always)]
    pub const fn rxeof_num(self) -> RXEOF_NUM {
        unsafe { <RXEOF_NUM>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Constant single channel data"]
    #[inline(always)]
    pub const fn conf_sigle_data(self) -> CONF_SIGLE_DATA {
        unsafe { <CONF_SIGLE_DATA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - I2S channel configuration register"]
    #[inline(always)]
    pub const fn conf_chan(self) -> CONF_CHAN {
        unsafe { <CONF_CHAN>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - I2S DMA TX configuration register"]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - I2S DMA RX configuration register"]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Address of outlink descriptor that produces EOF"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Address of inlink descriptor that produces EOF"]
    #[inline(always)]
    pub const fn in_eof_des_addr(self) -> IN_EOF_DES_ADDR {
        unsafe { <IN_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Address of buffer relative to the outlink descriptor that produces EOF"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - Address of current inlink descriptor"]
    #[inline(always)]
    pub const fn inlink_dscr(self) -> INLINK_DSCR {
        unsafe { <INLINK_DSCR>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Address of next inlink descriptor"]
    #[inline(always)]
    pub const fn inlink_dscr_bf0(self) -> INLINK_DSCR_BF0 {
        unsafe { <INLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Address of next inlink data buffer"]
    #[inline(always)]
    pub const fn inlink_dscr_bf1(self) -> INLINK_DSCR_BF1 {
        unsafe { <INLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Address of current outlink descriptor"]
    #[inline(always)]
    pub const fn outlink_dscr(self) -> OUTLINK_DSCR {
        unsafe { <OUTLINK_DSCR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Address of next outlink descriptor"]
    #[inline(always)]
    pub const fn outlink_dscr_bf0(self) -> OUTLINK_DSCR_BF0 {
        unsafe { <OUTLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Address of next outlink data buffer"]
    #[inline(always)]
    pub const fn outlink_dscr_bf1(self) -> OUTLINK_DSCR_BF1 {
        unsafe { <OUTLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - I2S DMA configuration register"]
    #[inline(always)]
    pub const fn lc_conf(self) -> LC_CONF {
        unsafe { <LC_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - APB out FIFO mode register"]
    #[inline(always)]
    pub const fn outfifo_push(self) -> OUTFIFO_PUSH {
        unsafe { <OUTFIFO_PUSH>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - APB in FIFO mode register"]
    #[inline(always)]
    pub const fn infifo_pop(self) -> INFIFO_POP {
        unsafe { <INFIFO_POP>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - I2S DMA TX status"]
    #[inline(always)]
    pub const fn lc_state0(self) -> LC_STATE0 {
        unsafe { <LC_STATE0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - I2S DMA RX status"]
    #[inline(always)]
    pub const fn lc_state1(self) -> LC_STATE1 {
        unsafe { <LC_STATE1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - I2S Hung configuration register"]
    #[inline(always)]
    pub const fn lc_hung_conf(self) -> LC_HUNG_CONF {
        unsafe { <LC_HUNG_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0xa0 - I2S configuration register 1"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - I2S power-down configuration register"]
    #[inline(always)]
    pub const fn pd_conf(self) -> PD_CONF {
        unsafe { <PD_CONF>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - I2S configuration register 2"]
    #[inline(always)]
    pub const fn conf2(self) -> CONF2 {
        unsafe { <CONF2>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - I2S module clock configuration register"]
    #[inline(always)]
    pub const fn clkm_conf(self) -> CLKM_CONF {
        unsafe { <CLKM_CONF>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - I2S sample rate register"]
    #[inline(always)]
    pub const fn sample_rate_conf(self) -> SAMPLE_RATE_CONF {
        unsafe { <SAMPLE_RATE_CONF>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xbc - I2S TX status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "I2S configuration register\n\nRead-write, reset value `0x000c_0300`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "I2S configuration register"]
pub mod conf;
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
#[doc = "I2S timing register\n\nRead-write, reset value `0`. Fields: [`R`](timing::R), [`W`](timing::W)."]
pub type TIMING = crate::Reg<timing::TIMING_SPEC>;
#[doc = "I2S timing register"]
pub mod timing;
#[doc = "I2S FIFO configuration register\n\nRead-write, reset value `0x1820`. Fields: [`R`](fifo_conf::R), [`W`](fifo_conf::W)."]
pub type FIFO_CONF = crate::Reg<fifo_conf::FIFO_CONF_SPEC>;
#[doc = "I2S FIFO configuration register"]
pub mod fifo_conf;
#[doc = "I2S DMA RX EOF data length\n\nRead-write, reset value `0x40`. Fields: [`R`](rxeof_num::R), [`W`](rxeof_num::W)."]
pub type RXEOF_NUM = crate::Reg<rxeof_num::RXEOF_NUM_SPEC>;
#[doc = "I2S DMA RX EOF data length"]
pub mod rxeof_num;
#[doc = "Constant single channel data\n\nRead-write, reset value `0`. Fields: [`R`](conf_sigle_data::R), [`W`](conf_sigle_data::W)."]
pub type CONF_SIGLE_DATA = crate::Reg<conf_sigle_data::CONF_SIGLE_DATA_SPEC>;
#[doc = "Constant single channel data"]
pub mod conf_sigle_data;
#[doc = "I2S channel configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf_chan::R), [`W`](conf_chan::W)."]
pub type CONF_CHAN = crate::Reg<conf_chan::CONF_CHAN_SPEC>;
#[doc = "I2S channel configuration register"]
pub mod conf_chan;
#[doc = "I2S DMA TX configuration register\n\nRead-write, reset value `0`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "I2S DMA TX configuration register"]
pub mod out_link;
#[doc = "I2S DMA RX configuration register\n\nRead-write, reset value `0`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "I2S DMA RX configuration register"]
pub mod in_link;
#[doc = "Address of outlink descriptor that produces EOF\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Address of outlink descriptor that produces EOF"]
pub mod out_eof_des_addr;
#[doc = "Address of inlink descriptor that produces EOF\n\nRead-only, reset value `0`. Fields: [`R`](in_eof_des_addr::R)."]
pub type IN_EOF_DES_ADDR = crate::Reg<in_eof_des_addr::IN_EOF_DES_ADDR_SPEC>;
#[doc = "Address of inlink descriptor that produces EOF"]
pub mod in_eof_des_addr;
#[doc = "Address of buffer relative to the outlink descriptor that produces EOF\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "Address of buffer relative to the outlink descriptor that produces EOF"]
pub mod out_eof_bfr_des_addr;
#[doc = "Address of current inlink descriptor\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr::R)."]
pub type INLINK_DSCR = crate::Reg<inlink_dscr::INLINK_DSCR_SPEC>;
#[doc = "Address of current inlink descriptor"]
pub mod inlink_dscr;
#[doc = "Address of next inlink descriptor\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr_bf0::R)."]
pub type INLINK_DSCR_BF0 = crate::Reg<inlink_dscr_bf0::INLINK_DSCR_BF0_SPEC>;
#[doc = "Address of next inlink descriptor"]
pub mod inlink_dscr_bf0;
#[doc = "Address of next inlink data buffer\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr_bf1::R)."]
pub type INLINK_DSCR_BF1 = crate::Reg<inlink_dscr_bf1::INLINK_DSCR_BF1_SPEC>;
#[doc = "Address of next inlink data buffer"]
pub mod inlink_dscr_bf1;
#[doc = "Address of current outlink descriptor\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr::R)."]
pub type OUTLINK_DSCR = crate::Reg<outlink_dscr::OUTLINK_DSCR_SPEC>;
#[doc = "Address of current outlink descriptor"]
pub mod outlink_dscr;
#[doc = "Address of next outlink descriptor\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr_bf0::R)."]
pub type OUTLINK_DSCR_BF0 = crate::Reg<outlink_dscr_bf0::OUTLINK_DSCR_BF0_SPEC>;
#[doc = "Address of next outlink descriptor"]
pub mod outlink_dscr_bf0;
#[doc = "Address of next outlink data buffer\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr_bf1::R)."]
pub type OUTLINK_DSCR_BF1 = crate::Reg<outlink_dscr_bf1::OUTLINK_DSCR_BF1_SPEC>;
#[doc = "Address of next outlink data buffer"]
pub mod outlink_dscr_bf1;
#[doc = "I2S DMA configuration register\n\nRead-write, reset value `0x0100`. Fields: [`R`](lc_conf::R), [`W`](lc_conf::W)."]
pub type LC_CONF = crate::Reg<lc_conf::LC_CONF_SPEC>;
#[doc = "I2S DMA configuration register"]
pub mod lc_conf;
#[doc = "APB out FIFO mode register\n\nRead-write, reset value `0`. Fields: [`R`](outfifo_push::R), [`W`](outfifo_push::W)."]
pub type OUTFIFO_PUSH = crate::Reg<outfifo_push::OUTFIFO_PUSH_SPEC>;
#[doc = "APB out FIFO mode register"]
pub mod outfifo_push;
#[doc = "APB in FIFO mode register\n\nRead-write, reset value `0`. Fields: [`R`](infifo_pop::R), [`W`](infifo_pop::W)."]
pub type INFIFO_POP = crate::Reg<infifo_pop::INFIFO_POP_SPEC>;
#[doc = "APB in FIFO mode register"]
pub mod infifo_pop;
#[doc = "I2S DMA TX status\n\nRead-only, reset value `0`. Fields: [`R`](lc_state0::R)."]
pub type LC_STATE0 = crate::Reg<lc_state0::LC_STATE0_SPEC>;
#[doc = "I2S DMA TX status"]
pub mod lc_state0;
#[doc = "I2S DMA RX status\n\nRead-only, reset value `0`. Fields: [`R`](lc_state1::R)."]
pub type LC_STATE1 = crate::Reg<lc_state1::LC_STATE1_SPEC>;
#[doc = "I2S DMA RX status"]
pub mod lc_state1;
#[doc = "I2S Hung configuration register\n\nRead-write, reset value `0x0810`. Fields: [`R`](lc_hung_conf::R), [`W`](lc_hung_conf::W)."]
pub type LC_HUNG_CONF = crate::Reg<lc_hung_conf::LC_HUNG_CONF_SPEC>;
#[doc = "I2S Hung configuration register"]
pub mod lc_hung_conf;
#[doc = "I2S configuration register 1\n\nRead-write, reset value `0x89`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "I2S configuration register 1"]
pub mod conf1;
#[doc = "I2S power-down configuration register\n\nRead-write, reset value `0x2a`. Fields: [`R`](pd_conf::R), [`W`](pd_conf::W)."]
pub type PD_CONF = crate::Reg<pd_conf::PD_CONF_SPEC>;
#[doc = "I2S power-down configuration register"]
pub mod pd_conf;
#[doc = "I2S configuration register 2\n\nRead-write, reset value `0`. Fields: [`R`](conf2::R), [`W`](conf2::W)."]
pub type CONF2 = crate::Reg<conf2::CONF2_SPEC>;
#[doc = "I2S configuration register 2"]
pub mod conf2;
#[doc = "I2S module clock configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](clkm_conf::R), [`W`](clkm_conf::W)."]
pub type CLKM_CONF = crate::Reg<clkm_conf::CLKM_CONF_SPEC>;
#[doc = "I2S module clock configuration register"]
pub mod clkm_conf;
#[doc = "I2S sample rate register\n\nRead-write, reset value `0x0041_0186`. Fields: [`R`](sample_rate_conf::R), [`W`](sample_rate_conf::W)."]
pub type SAMPLE_RATE_CONF = crate::Reg<sample_rate_conf::SAMPLE_RATE_CONF_SPEC>;
#[doc = "I2S sample rate register"]
pub mod sample_rate_conf;
#[doc = "I2S TX status register\n\nRead-only, reset value `0x01`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "I2S TX status register"]
pub mod state;
pub use crate::aes::{date, DATE};

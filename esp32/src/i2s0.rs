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
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn timing(self) -> TIMING {
        unsafe { <TIMING>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn fifo_conf(self) -> FIFO_CONF {
        unsafe { <FIFO_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn rxeof_num(self) -> RXEOF_NUM {
        unsafe { <RXEOF_NUM>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn conf_sigle_data(self) -> CONF_SIGLE_DATA {
        unsafe { <CONF_SIGLE_DATA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn conf_chan(self) -> CONF_CHAN {
        unsafe { <CONF_CHAN>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn in_eof_des_addr(self) -> IN_EOF_DES_ADDR {
        unsafe { <IN_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn inlink_dscr(self) -> INLINK_DSCR {
        unsafe { <INLINK_DSCR>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn inlink_dscr_bf0(self) -> INLINK_DSCR_BF0 {
        unsafe { <INLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn inlink_dscr_bf1(self) -> INLINK_DSCR_BF1 {
        unsafe { <INLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn outlink_dscr(self) -> OUTLINK_DSCR {
        unsafe { <OUTLINK_DSCR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn outlink_dscr_bf0(self) -> OUTLINK_DSCR_BF0 {
        unsafe { <OUTLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn outlink_dscr_bf1(self) -> OUTLINK_DSCR_BF1 {
        unsafe { <OUTLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn lc_conf(self) -> LC_CONF {
        unsafe { <LC_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn outfifo_push(self) -> OUTFIFO_PUSH {
        unsafe { <OUTFIFO_PUSH>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn infifo_pop(self) -> INFIFO_POP {
        unsafe { <INFIFO_POP>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn lc_state0(self) -> LC_STATE0 {
        unsafe { <LC_STATE0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn lc_state1(self) -> LC_STATE1 {
        unsafe { <LC_STATE1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn lc_hung_conf(self) -> LC_HUNG_CONF {
        unsafe { <LC_HUNG_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn cvsd_conf0(self) -> CVSD_CONF0 {
        unsafe { <CVSD_CONF0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn cvsd_conf1(self) -> CVSD_CONF1 {
        unsafe { <CVSD_CONF1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn cvsd_conf2(self) -> CVSD_CONF2 {
        unsafe { <CVSD_CONF2>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn plc_conf0(self) -> PLC_CONF0 {
        unsafe { <PLC_CONF0>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn plc_conf1(self) -> PLC_CONF1 {
        unsafe { <PLC_CONF1>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn plc_conf2(self) -> PLC_CONF2 {
        unsafe { <PLC_CONF2>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn esco_conf0(self) -> ESCO_CONF0 {
        unsafe { <ESCO_CONF0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn sco_conf0(self) -> SCO_CONF0 {
        unsafe { <SCO_CONF0>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn pd_conf(self) -> PD_CONF {
        unsafe { <PD_CONF>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn conf2(self) -> CONF2 {
        unsafe { <CONF2>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn clkm_conf(self) -> CLKM_CONF {
        unsafe { <CLKM_CONF>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn sample_rate_conf(self) -> SAMPLE_RATE_CONF {
        unsafe { <SAMPLE_RATE_CONF>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn pdm_conf(self) -> PDM_CONF {
        unsafe { <PDM_CONF>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn pdm_freq_conf(self) -> PDM_FREQ_CONF {
        unsafe { <PDM_FREQ_CONF>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Read-write, reset value `0x0003_0300`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = ""]
pub mod conf;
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
#[doc = "Read-write, reset value `0`. Fields: [`R`](timing::R), [`W`](timing::W)."]
pub type TIMING = crate::Reg<timing::TIMING_SPEC>;
#[doc = ""]
pub mod timing;
#[doc = "Read-write, reset value `0x1820`. Fields: [`R`](fifo_conf::R), [`W`](fifo_conf::W)."]
pub type FIFO_CONF = crate::Reg<fifo_conf::FIFO_CONF_SPEC>;
#[doc = ""]
pub mod fifo_conf;
#[doc = "Read-write, reset value `0x40`. Fields: [`R`](rxeof_num::R), [`W`](rxeof_num::W)."]
pub type RXEOF_NUM = crate::Reg<rxeof_num::RXEOF_NUM_SPEC>;
#[doc = ""]
pub mod rxeof_num;
#[doc = "Read-write, reset value `0`. Fields: [`R`](conf_sigle_data::R), [`W`](conf_sigle_data::W)."]
pub type CONF_SIGLE_DATA = crate::Reg<conf_sigle_data::CONF_SIGLE_DATA_SPEC>;
#[doc = ""]
pub mod conf_sigle_data;
#[doc = "Read-write, reset value `0`. Fields: [`R`](conf_chan::R), [`W`](conf_chan::W)."]
pub type CONF_CHAN = crate::Reg<conf_chan::CONF_CHAN_SPEC>;
#[doc = ""]
pub mod conf_chan;
#[doc = "Read-write, reset value `0`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = ""]
pub mod out_link;
#[doc = "Read-write, reset value `0`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = ""]
pub mod in_link;
#[doc = "Read-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod out_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](in_eof_des_addr::R)."]
pub type IN_EOF_DES_ADDR = crate::Reg<in_eof_des_addr::IN_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod in_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = ""]
pub mod out_eof_bfr_des_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = ""]
pub mod ahb_test;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr::R)."]
pub type INLINK_DSCR = crate::Reg<inlink_dscr::INLINK_DSCR_SPEC>;
#[doc = ""]
pub mod inlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr_bf0::R)."]
pub type INLINK_DSCR_BF0 = crate::Reg<inlink_dscr_bf0::INLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod inlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr_bf1::R)."]
pub type INLINK_DSCR_BF1 = crate::Reg<inlink_dscr_bf1::INLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod inlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr::R)."]
pub type OUTLINK_DSCR = crate::Reg<outlink_dscr::OUTLINK_DSCR_SPEC>;
#[doc = ""]
pub mod outlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr_bf0::R)."]
pub type OUTLINK_DSCR_BF0 = crate::Reg<outlink_dscr_bf0::OUTLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod outlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr_bf1::R)."]
pub type OUTLINK_DSCR_BF1 = crate::Reg<outlink_dscr_bf1::OUTLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod outlink_dscr_bf1;
#[doc = "Read-write, reset value `0x0100`. Fields: [`R`](lc_conf::R), [`W`](lc_conf::W)."]
pub type LC_CONF = crate::Reg<lc_conf::LC_CONF_SPEC>;
#[doc = ""]
pub mod lc_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](outfifo_push::R), [`W`](outfifo_push::W)."]
pub type OUTFIFO_PUSH = crate::Reg<outfifo_push::OUTFIFO_PUSH_SPEC>;
#[doc = ""]
pub mod outfifo_push;
#[doc = "Read-write, reset value `0`. Fields: [`R`](infifo_pop::R), [`W`](infifo_pop::W)."]
pub type INFIFO_POP = crate::Reg<infifo_pop::INFIFO_POP_SPEC>;
#[doc = ""]
pub mod infifo_pop;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lc_state0::R)."]
pub type LC_STATE0 = crate::Reg<lc_state0::LC_STATE0_SPEC>;
#[doc = ""]
pub mod lc_state0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lc_state1::R)."]
pub type LC_STATE1 = crate::Reg<lc_state1::LC_STATE1_SPEC>;
#[doc = ""]
pub mod lc_state1;
#[doc = "Read-write, reset value `0x0810`. Fields: [`R`](lc_hung_conf::R), [`W`](lc_hung_conf::W)."]
pub type LC_HUNG_CONF = crate::Reg<lc_hung_conf::LC_HUNG_CONF_SPEC>;
#[doc = ""]
pub mod lc_hung_conf;
#[doc = "Read-write, reset value `0x8000_7fff`. Fields: [`R`](cvsd_conf0::R), [`W`](cvsd_conf0::W)."]
pub type CVSD_CONF0 = crate::Reg<cvsd_conf0::CVSD_CONF0_SPEC>;
#[doc = ""]
pub mod cvsd_conf0;
#[doc = "Read-write, reset value `0x000a_0500`. Fields: [`R`](cvsd_conf1::R), [`W`](cvsd_conf1::W)."]
pub type CVSD_CONF1 = crate::Reg<cvsd_conf1::CVSD_CONF1_SPEC>;
#[doc = ""]
pub mod cvsd_conf1;
#[doc = "Read-write, reset value `0x0005_02a4`. Fields: [`R`](cvsd_conf2::R), [`W`](cvsd_conf2::W)."]
pub type CVSD_CONF2 = crate::Reg<cvsd_conf2::CVSD_CONF2_SPEC>;
#[doc = ""]
pub mod cvsd_conf2;
#[doc = "Read-write, reset value `0x08a8_0339`. Fields: [`R`](plc_conf0::R), [`W`](plc_conf0::W)."]
pub type PLC_CONF0 = crate::Reg<plc_conf0::PLC_CONF0_SPEC>;
#[doc = ""]
pub mod plc_conf0;
#[doc = "Read-write, reset value `0xa017_8a05`. Fields: [`R`](plc_conf1::R), [`W`](plc_conf1::W)."]
pub type PLC_CONF1 = crate::Reg<plc_conf1::PLC_CONF1_SPEC>;
#[doc = ""]
pub mod plc_conf1;
#[doc = "Read-write, reset value `0x28`. Fields: [`R`](plc_conf2::R), [`W`](plc_conf2::W)."]
pub type PLC_CONF2 = crate::Reg<plc_conf2::PLC_CONF2_SPEC>;
#[doc = ""]
pub mod plc_conf2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](esco_conf0::R), [`W`](esco_conf0::W)."]
pub type ESCO_CONF0 = crate::Reg<esco_conf0::ESCO_CONF0_SPEC>;
#[doc = ""]
pub mod esco_conf0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sco_conf0::R), [`W`](sco_conf0::W)."]
pub type SCO_CONF0 = crate::Reg<sco_conf0::SCO_CONF0_SPEC>;
#[doc = ""]
pub mod sco_conf0;
#[doc = "Read-write, reset value `0x89`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = ""]
pub mod conf1;
#[doc = "Read-write, reset value `0x0a`. Fields: [`R`](pd_conf::R), [`W`](pd_conf::W)."]
pub type PD_CONF = crate::Reg<pd_conf::PD_CONF_SPEC>;
#[doc = ""]
pub mod pd_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](conf2::R), [`W`](conf2::W)."]
pub type CONF2 = crate::Reg<conf2::CONF2_SPEC>;
#[doc = ""]
pub mod conf2;
#[doc = "Read-write, reset value `0x04`. Fields: [`R`](clkm_conf::R), [`W`](clkm_conf::W)."]
pub type CLKM_CONF = crate::Reg<clkm_conf::CLKM_CONF_SPEC>;
#[doc = ""]
pub mod clkm_conf;
#[doc = "Read-write, reset value `0x0041_0186`. Fields: [`R`](sample_rate_conf::R), [`W`](sample_rate_conf::W)."]
pub type SAMPLE_RATE_CONF = crate::Reg<sample_rate_conf::SAMPLE_RATE_CONF_SPEC>;
#[doc = ""]
pub mod sample_rate_conf;
#[doc = "Read-write, reset value `0x0155_0020`. Fields: [`R`](pdm_conf::R), [`W`](pdm_conf::W)."]
pub type PDM_CONF = crate::Reg<pdm_conf::PDM_CONF_SPEC>;
#[doc = ""]
pub mod pdm_conf;
#[doc = "Read-write, reset value `0x000f_01e0`. Fields: [`R`](pdm_freq_conf::R), [`W`](pdm_freq_conf::W)."]
pub type PDM_FREQ_CONF = crate::Reg<pdm_freq_conf::PDM_FREQ_CONF_SPEC>;
#[doc = ""]
pub mod pdm_freq_conf;
#[doc = "Read-only, reset value `0x07`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = ""]
pub mod state;
pub use crate::apb_ctrl::{date, DATE};

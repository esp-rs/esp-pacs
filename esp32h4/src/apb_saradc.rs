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
    #[doc = "0x00 - digital saradc configure register"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - digital saradc configure register"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - digital saradc configure register"]
    #[inline(always)]
    pub const fn filter_ctrl1(self) -> FILTER_CTRL1 {
        unsafe { <FILTER_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - digital saradc configure register"]
    #[inline(always)]
    pub const fn fsm_wait(self) -> FSM_WAIT {
        unsafe { <FSM_WAIT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar1_status(self) -> SAR1_STATUS {
        unsafe { <SAR1_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar2_status(self) -> SAR2_STATUS {
        unsafe { <SAR2_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar_patt_tab1(self) -> SAR_PATT_TAB1 {
        unsafe { <SAR_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar_patt_tab2(self) -> SAR_PATT_TAB2 {
        unsafe { <SAR_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - digital saradc configure register"]
    #[inline(always)]
    pub const fn onetime_sample(self) -> ONETIME_SAMPLE {
        unsafe { <ONETIME_SAMPLE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - digital saradc configure register"]
    #[inline(always)]
    pub const fn arb_ctrl(self) -> ARB_CTRL {
        unsafe { <ARB_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - digital saradc configure register"]
    #[inline(always)]
    pub const fn filter_ctrl0(self) -> FILTER_CTRL0 {
        unsafe { <FILTER_CTRL0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar1data_status(self) -> SAR1DATA_STATUS {
        unsafe { <SAR1DATA_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar2data_status(self) -> SAR2DATA_STATUS {
        unsafe { <SAR2DATA_STATUS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres0_ctrl(self) -> THRES0_CTRL {
        unsafe { <THRES0_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres1_ctrl(self) -> THRES1_CTRL {
        unsafe { <THRES1_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres_ctrl(self) -> THRES_CTRL {
        unsafe { <THRES_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - digital saradc int register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - digital saradc configure register"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - digital saradc configure register"]
    #[inline(always)]
    pub const fn clkm_conf(self) -> CLKM_CONF {
        unsafe { <CLKM_CONF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - digital tsens configure register"]
    #[inline(always)]
    pub const fn apb_tsens_ctrl(self) -> APB_TSENS_CTRL {
        unsafe { <APB_TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - digital tsens configure register"]
    #[inline(always)]
    pub const fn tsens_ctrl2(self) -> TSENS_CTRL2 {
        unsafe { <TSENS_CTRL2>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - digital saradc configure register"]
    #[inline(always)]
    pub const fn cali(self) -> CALI {
        unsafe { <CALI>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - digital tsens configure register"]
    #[inline(always)]
    pub const fn apb_tsens_wake(self) -> APB_TSENS_WAKE {
        unsafe { <APB_TSENS_WAKE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - digital tsens configure register"]
    #[inline(always)]
    pub const fn apb_tsens_sample(self) -> APB_TSENS_SAMPLE {
        unsafe { <APB_TSENS_SAMPLE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x3fc - version"]
    #[inline(always)]
    pub const fn ctrl_date(self) -> CTRL_DATE {
        unsafe { <CTRL_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x4003_8240`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "digital saradc configure register"]
pub mod ctrl;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0xa1fe`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "digital saradc configure register"]
pub mod ctrl2;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0`. Fields: [`R`](filter_ctrl1::R), [`W`](filter_ctrl1::W)."]
pub type FILTER_CTRL1 = crate::Reg<filter_ctrl1::FILTER_CTRL1_SPEC>;
#[doc = "digital saradc configure register"]
pub mod filter_ctrl1;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x00ff_0808`. Fields: [`R`](fsm_wait::R), [`W`](fsm_wait::W)."]
pub type FSM_WAIT = crate::Reg<fsm_wait::FSM_WAIT_SPEC>;
#[doc = "digital saradc configure register"]
pub mod fsm_wait;
#[doc = "digital saradc configure register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](sar1_status::R)."]
pub type SAR1_STATUS = crate::Reg<sar1_status::SAR1_STATUS_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar1_status;
#[doc = "digital saradc configure register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](sar2_status::R)."]
pub type SAR2_STATUS = crate::Reg<sar2_status::SAR2_STATUS_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar2_status;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x00ff_ffff`. Fields: [`R`](sar_patt_tab1::R), [`W`](sar_patt_tab1::W)."]
pub type SAR_PATT_TAB1 = crate::Reg<sar_patt_tab1::SAR_PATT_TAB1_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar_patt_tab1;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x00ff_ffff`. Fields: [`R`](sar_patt_tab2::R), [`W`](sar_patt_tab2::W)."]
pub type SAR_PATT_TAB2 = crate::Reg<sar_patt_tab2::SAR_PATT_TAB2_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar_patt_tab2;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x1a00_0000`. Fields: [`R`](onetime_sample::R), [`W`](onetime_sample::W)."]
pub type ONETIME_SAMPLE = crate::Reg<onetime_sample::ONETIME_SAMPLE_SPEC>;
#[doc = "digital saradc configure register"]
pub mod onetime_sample;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x0900`. Fields: [`R`](arb_ctrl::R), [`W`](arb_ctrl::W)."]
pub type ARB_CTRL = crate::Reg<arb_ctrl::ARB_CTRL_SPEC>;
#[doc = "digital saradc configure register"]
pub mod arb_ctrl;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x0374_0000`. Fields: [`R`](filter_ctrl0::R), [`W`](filter_ctrl0::W)."]
pub type FILTER_CTRL0 = crate::Reg<filter_ctrl0::FILTER_CTRL0_SPEC>;
#[doc = "digital saradc configure register"]
pub mod filter_ctrl0;
#[doc = "digital saradc configure register\n\nRead-only, reset value `0`. Fields: [`R`](sar1data_status::R)."]
pub type SAR1DATA_STATUS = crate::Reg<sar1data_status::SAR1DATA_STATUS_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar1data_status;
#[doc = "digital saradc configure register\n\nRead-only, reset value `0`. Fields: [`R`](sar2data_status::R)."]
pub type SAR2DATA_STATUS = crate::Reg<sar2data_status::SAR2DATA_STATUS_SPEC>;
#[doc = "digital saradc configure register"]
pub mod sar2data_status;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x0003_ffed`. Fields: [`R`](thres0_ctrl::R), [`W`](thres0_ctrl::W)."]
pub type THRES0_CTRL = crate::Reg<thres0_ctrl::THRES0_CTRL_SPEC>;
#[doc = "digital saradc configure register"]
pub mod thres0_ctrl;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x0003_ffed`. Fields: [`R`](thres1_ctrl::R), [`W`](thres1_ctrl::W)."]
pub type THRES1_CTRL = crate::Reg<thres1_ctrl::THRES1_CTRL_SPEC>;
#[doc = "digital saradc configure register"]
pub mod thres1_ctrl;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0`. Fields: [`R`](thres_ctrl::R), [`W`](thres_ctrl::W)."]
pub type THRES_CTRL = crate::Reg<thres_ctrl::THRES_CTRL_SPEC>;
#[doc = "digital saradc configure register"]
pub mod thres_ctrl;
#[doc = "digital saradc int register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "digital saradc int register"]
pub mod int_ena;
#[doc = "digital saradc int register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "digital saradc int register"]
pub mod int_raw;
#[doc = "digital saradc int register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "digital saradc int register"]
pub mod int_st;
#[doc = "digital saradc int register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "digital saradc int register"]
pub mod int_clr;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0xff`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "digital saradc configure register"]
pub mod dma_conf;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x04`. Fields: [`R`](clkm_conf::R), [`W`](clkm_conf::W)."]
pub type CLKM_CONF = crate::Reg<clkm_conf::CLKM_CONF_SPEC>;
#[doc = "digital saradc configure register"]
pub mod clkm_conf;
#[doc = "digital tsens configure register\n\nRead-write, reset value `0x0001_8080`. Fields: [`R`](apb_tsens_ctrl::R), [`W`](apb_tsens_ctrl::W)."]
pub type APB_TSENS_CTRL = crate::Reg<apb_tsens_ctrl::APB_TSENS_CTRL_SPEC>;
#[doc = "digital tsens configure register"]
pub mod apb_tsens_ctrl;
#[doc = "digital tsens configure register\n\nRead-write, reset value `0x4002`. Fields: [`R`](tsens_ctrl2::R), [`W`](tsens_ctrl2::W)."]
pub type TSENS_CTRL2 = crate::Reg<tsens_ctrl2::TSENS_CTRL2_SPEC>;
#[doc = "digital tsens configure register"]
pub mod tsens_ctrl2;
#[doc = "digital saradc configure register\n\nRead-write, reset value `0x8000`. Fields: [`R`](cali::R), [`W`](cali::W)."]
pub type CALI = crate::Reg<cali::CALI_SPEC>;
#[doc = "digital saradc configure register"]
pub mod cali;
#[doc = "digital tsens configure register\n\nRead-write, reset value `0xff00`. Fields: [`R`](apb_tsens_wake::R), [`W`](apb_tsens_wake::W)."]
pub type APB_TSENS_WAKE = crate::Reg<apb_tsens_wake::APB_TSENS_WAKE_SPEC>;
#[doc = "digital tsens configure register"]
pub mod apb_tsens_wake;
#[doc = "digital tsens configure register\n\nRead-write, reset value `0x14`. Fields: [`R`](apb_tsens_sample::R), [`W`](apb_tsens_sample::W)."]
pub type APB_TSENS_SAMPLE = crate::Reg<apb_tsens_sample::APB_TSENS_SAMPLE_SPEC>;
#[doc = "digital tsens configure register"]
pub mod apb_tsens_sample;
pub use crate::dma::{date as ctrl_date, DATE as CTRL_DATE};

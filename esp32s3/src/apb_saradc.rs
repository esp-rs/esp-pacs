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
    #[doc = "0x00 - configure apb saradc controller"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - configure apb saradc controller"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - configure saradc filter"]
    #[inline(always)]
    pub const fn filter_ctrl1(self) -> FILTER_CTRL1 {
        unsafe { <FILTER_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - configure apb saradc fsm"]
    #[inline(always)]
    pub const fn fsm_wait(self) -> FSM_WAIT {
        unsafe { <FSM_WAIT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - saradc1 status for debug"]
    #[inline(always)]
    pub const fn sar1_status(self) -> SAR1_STATUS {
        unsafe { <SAR1_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - saradc2 status for debug"]
    #[inline(always)]
    pub const fn sar2_status(self) -> SAR2_STATUS {
        unsafe { <SAR2_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar1_patt_tab1(self) -> SAR1_PATT_TAB1 {
        unsafe { <SAR1_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar1_patt_tab2(self) -> SAR1_PATT_TAB2 {
        unsafe { <SAR1_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar1_patt_tab3(self) -> SAR1_PATT_TAB3 {
        unsafe { <SAR1_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar1_patt_tab4(self) -> SAR1_PATT_TAB4 {
        unsafe { <SAR1_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar2_patt_tab1(self) -> SAR2_PATT_TAB1 {
        unsafe { <SAR2_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar2_patt_tab2(self) -> SAR2_PATT_TAB2 {
        unsafe { <SAR2_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar2_patt_tab3(self) -> SAR2_PATT_TAB3 {
        unsafe { <SAR2_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - configure apb saradc pattern table"]
    #[inline(always)]
    pub const fn sar2_patt_tab4(self) -> SAR2_PATT_TAB4 {
        unsafe { <SAR2_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - configure apb saradc arbit"]
    #[inline(always)]
    pub const fn arb_ctrl(self) -> ARB_CTRL {
        unsafe { <ARB_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure apb saradc arbit"]
    #[inline(always)]
    pub const fn filter_ctrl0(self) -> FILTER_CTRL0 {
        unsafe { <FILTER_CTRL0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - get apb saradc sample data"]
    #[inline(always)]
    pub const fn apb_saradc1_data_status(self) -> APB_SARADC1_DATA_STATUS {
        unsafe { <APB_SARADC1_DATA_STATUS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - configure apb saradc thres monitor"]
    #[inline(always)]
    pub const fn thres0_ctrl(self) -> THRES0_CTRL {
        unsafe { <THRES0_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - configure apb saradc thres monitor"]
    #[inline(always)]
    pub const fn thres1_ctrl(self) -> THRES1_CTRL {
        unsafe { <THRES1_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x58 - configure thres monitor enable"]
    #[inline(always)]
    pub const fn thres_ctrl(self) -> THRES_CTRL {
        unsafe { <THRES_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - enable interrupt"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - raw of interrupt"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - state of interrupt"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - clear interrupt"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - configure apb saradc dma"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - configure apb saradc clock"]
    #[inline(always)]
    pub const fn clkm_conf(self) -> CLKM_CONF {
        unsafe { <CLKM_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x78 - get apb saradc2 sample data"]
    #[inline(always)]
    pub const fn apb_saradc2_data_status(self) -> APB_SARADC2_DATA_STATUS {
        unsafe { <APB_SARADC2_DATA_STATUS>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x3fc - version"]
    #[inline(always)]
    pub const fn ctrl_date(self) -> CTRL_DATE {
        unsafe { <CTRL_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "configure apb saradc controller\n\nRead-write, reset value `0x407f_8240`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "configure apb saradc controller"]
pub mod ctrl;
#[doc = "configure apb saradc controller\n\nRead-write, reset value `0xa1fe`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "configure apb saradc controller"]
pub mod ctrl2;
#[doc = "configure saradc filter\n\nRead-write, reset value `0`. Fields: [`R`](filter_ctrl1::R), [`W`](filter_ctrl1::W)."]
pub type FILTER_CTRL1 = crate::Reg<filter_ctrl1::FILTER_CTRL1_SPEC>;
#[doc = "configure saradc filter"]
pub mod filter_ctrl1;
#[doc = "configure apb saradc fsm\n\nRead-write, reset value `0x00ff_0808`. Fields: [`R`](fsm_wait::R), [`W`](fsm_wait::W)."]
pub type FSM_WAIT = crate::Reg<fsm_wait::FSM_WAIT_SPEC>;
#[doc = "configure apb saradc fsm"]
pub mod fsm_wait;
#[doc = "saradc1 status for debug\n\nRead-only, reset value `0`. Fields: [`R`](sar1_status::R)."]
pub type SAR1_STATUS = crate::Reg<sar1_status::SAR1_STATUS_SPEC>;
#[doc = "saradc1 status for debug"]
pub mod sar1_status;
#[doc = "saradc2 status for debug\n\nRead-only, reset value `0`. Fields: [`R`](sar2_status::R)."]
pub type SAR2_STATUS = crate::Reg<sar2_status::SAR2_STATUS_SPEC>;
#[doc = "saradc2 status for debug"]
pub mod sar2_status;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab1::R), [`W`](sar1_patt_tab1::W)."]
pub type SAR1_PATT_TAB1 = crate::Reg<sar1_patt_tab1::SAR1_PATT_TAB1_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar1_patt_tab1;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab2::R), [`W`](sar1_patt_tab2::W)."]
pub type SAR1_PATT_TAB2 = crate::Reg<sar1_patt_tab2::SAR1_PATT_TAB2_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar1_patt_tab2;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab3::R), [`W`](sar1_patt_tab3::W)."]
pub type SAR1_PATT_TAB3 = crate::Reg<sar1_patt_tab3::SAR1_PATT_TAB3_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar1_patt_tab3;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab4::R), [`W`](sar1_patt_tab4::W)."]
pub type SAR1_PATT_TAB4 = crate::Reg<sar1_patt_tab4::SAR1_PATT_TAB4_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar1_patt_tab4;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab1::R), [`W`](sar2_patt_tab1::W)."]
pub type SAR2_PATT_TAB1 = crate::Reg<sar2_patt_tab1::SAR2_PATT_TAB1_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar2_patt_tab1;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab2::R), [`W`](sar2_patt_tab2::W)."]
pub type SAR2_PATT_TAB2 = crate::Reg<sar2_patt_tab2::SAR2_PATT_TAB2_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar2_patt_tab2;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab3::R), [`W`](sar2_patt_tab3::W)."]
pub type SAR2_PATT_TAB3 = crate::Reg<sar2_patt_tab3::SAR2_PATT_TAB3_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar2_patt_tab3;
#[doc = "configure apb saradc pattern table\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab4::R), [`W`](sar2_patt_tab4::W)."]
pub type SAR2_PATT_TAB4 = crate::Reg<sar2_patt_tab4::SAR2_PATT_TAB4_SPEC>;
#[doc = "configure apb saradc pattern table"]
pub mod sar2_patt_tab4;
#[doc = "configure apb saradc arbit\n\nRead-write, reset value `0x0900`. Fields: [`R`](arb_ctrl::R), [`W`](arb_ctrl::W)."]
pub type ARB_CTRL = crate::Reg<arb_ctrl::ARB_CTRL_SPEC>;
#[doc = "configure apb saradc arbit"]
pub mod arb_ctrl;
#[doc = "configure apb saradc arbit\n\nRead-write, reset value `0x006b_4000`. Fields: [`R`](filter_ctrl0::R), [`W`](filter_ctrl0::W)."]
pub type FILTER_CTRL0 = crate::Reg<filter_ctrl0::FILTER_CTRL0_SPEC>;
#[doc = "configure apb saradc arbit"]
pub mod filter_ctrl0;
#[doc = "get apb saradc sample data\n\nRead-only, reset value `0`. Fields: [`R`](apb_saradc1_data_status::R)."]
pub type APB_SARADC1_DATA_STATUS =
    crate::Reg<apb_saradc1_data_status::APB_SARADC1_DATA_STATUS_SPEC>;
#[doc = "get apb saradc sample data"]
pub mod apb_saradc1_data_status;
#[doc = "configure apb saradc thres monitor\n\nRead-write, reset value `0x0003_ffed`. Fields: [`R`](thres0_ctrl::R), [`W`](thres0_ctrl::W)."]
pub type THRES0_CTRL = crate::Reg<thres0_ctrl::THRES0_CTRL_SPEC>;
#[doc = "configure apb saradc thres monitor"]
pub mod thres0_ctrl;
#[doc = "configure apb saradc thres monitor\n\nRead-write, reset value `0x0003_ffed`. Fields: [`R`](thres1_ctrl::R), [`W`](thres1_ctrl::W)."]
pub type THRES1_CTRL = crate::Reg<thres1_ctrl::THRES1_CTRL_SPEC>;
#[doc = "configure apb saradc thres monitor"]
pub mod thres1_ctrl;
#[doc = "configure thres monitor enable\n\nRead-write, reset value `0`. Fields: [`R`](thres_ctrl::R), [`W`](thres_ctrl::W)."]
pub type THRES_CTRL = crate::Reg<thres_ctrl::THRES_CTRL_SPEC>;
#[doc = "configure thres monitor enable"]
pub mod thres_ctrl;
#[doc = "enable interrupt\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "enable interrupt"]
pub mod int_ena;
#[doc = "raw of interrupt\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "raw of interrupt"]
pub mod int_raw;
#[doc = "state of interrupt\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "state of interrupt"]
pub mod int_st;
#[doc = "clear interrupt\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "clear interrupt"]
pub mod int_clr;
#[doc = "configure apb saradc dma\n\nRead-write, reset value `0xff`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "configure apb saradc dma"]
pub mod dma_conf;
#[doc = "configure apb saradc clock\n\nRead-write, reset value `0x04`. Fields: [`R`](clkm_conf::R), [`W`](clkm_conf::W)."]
pub type CLKM_CONF = crate::Reg<clkm_conf::CLKM_CONF_SPEC>;
#[doc = "configure apb saradc clock"]
pub mod clkm_conf;
#[doc = "get apb saradc2 sample data\n\nRead-only, reset value `0`. Fields: [`R`](apb_saradc2_data_status::R)."]
pub type APB_SARADC2_DATA_STATUS =
    crate::Reg<apb_saradc2_data_status::APB_SARADC2_DATA_STATUS_SPEC>;
#[doc = "get apb saradc2 sample data"]
pub mod apb_saradc2_data_status;
pub use crate::aes::{date as ctrl_date, DATE as CTRL_DATE};

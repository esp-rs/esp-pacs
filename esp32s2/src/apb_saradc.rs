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
    #[doc = "0x00 - DIG ADC common configuration"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - DIG ADC common configuration"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - digital adc control register"]
    #[inline(always)]
    pub const fn fsm(self) -> FSM {
        unsafe { <FSM>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - configure saradc fsm internal parameter base on test"]
    #[inline(always)]
    pub const fn fsm_wait(self) -> FSM_WAIT {
        unsafe { <FSM_WAIT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - digital adc1 status"]
    #[inline(always)]
    pub const fn sar1_status(self) -> SAR1_STATUS {
        unsafe { <SAR1_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - digital adc2 status"]
    #[inline(always)]
    pub const fn sar2_status(self) -> SAR2_STATUS {
        unsafe { <SAR2_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - item 0 ~ 3 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub const fn sar1_patt_tab1(self) -> SAR1_PATT_TAB1 {
        unsafe { <SAR1_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Item 4 ~ 7 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub const fn sar1_patt_tab2(self) -> SAR1_PATT_TAB2 {
        unsafe { <SAR1_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Item 8 ~ 11 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub const fn sar1_patt_tab3(self) -> SAR1_PATT_TAB3 {
        unsafe { <SAR1_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Item 12 ~ 15 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub const fn sar1_patt_tab4(self) -> SAR1_PATT_TAB4 {
        unsafe { <SAR1_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - item 0 ~ 3 for pattern table 2 (each item one byte)"]
    #[inline(always)]
    pub const fn sar2_patt_tab1(self) -> SAR2_PATT_TAB1 {
        unsafe { <SAR2_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Item 4 ~ 7 for pattern table 2 (each item one byte)"]
    #[inline(always)]
    pub const fn sar2_patt_tab2(self) -> SAR2_PATT_TAB2 {
        unsafe { <SAR2_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Item 8 ~ 11 for pattern table 2 (each item one byte)"]
    #[inline(always)]
    pub const fn sar2_patt_tab3(self) -> SAR2_PATT_TAB3 {
        unsafe { <SAR2_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Item 12 ~ 15 for pattern table 2 (each item one byte)"]
    #[inline(always)]
    pub const fn sar2_patt_tab4(self) -> SAR2_PATT_TAB4 {
        unsafe { <SAR2_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Configure the settings of DIG ADC2 arbiter"]
    #[inline(always)]
    pub const fn arb_ctrl(self) -> ARB_CTRL {
        unsafe { <ARB_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Configure the settings of DIG ADC2 filter"]
    #[inline(always)]
    pub const fn filter_ctrl(self) -> FILTER_CTRL {
        unsafe { <FILTER_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Data status of DIG ADC2 filter"]
    #[inline(always)]
    pub const fn filter_status(self) -> FILTER_STATUS {
        unsafe { <FILTER_STATUS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Configure monitor threshold for DIG ADC2"]
    #[inline(always)]
    pub const fn thres_ctrl(self) -> THRES_CTRL {
        unsafe { <THRES_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Enable DIG ADC interrupts"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - DIG ADC interrupt raw bits"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - DIG ADC interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Clear DIG ADC interrupts"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Configure digital ADC DMA path"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Configure DIG ADC clock"]
    #[inline(always)]
    pub const fn clkm_conf(self) -> CLKM_CONF {
        unsafe { <CLKM_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Configure DAC settings"]
    #[inline(always)]
    pub const fn apb_dac_ctrl(self) -> APB_DAC_CTRL {
        unsafe { <APB_DAC_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn ctrl_date(self) -> CTRL_DATE {
        unsafe { <CTRL_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "DIG ADC common configuration\n\nRead-write, reset value `0x407f_8240`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "DIG ADC common configuration"]
pub mod ctrl;
#[doc = "DIG ADC common configuration\n\nRead-write, reset value `0xa1fe`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "DIG ADC common configuration"]
pub mod ctrl2;
#[doc = "digital adc control register\n\nRead-write, reset value `0x0200_0000`. Fields: [`R`](fsm::R), [`W`](fsm::W)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "digital adc control register"]
pub mod fsm;
#[doc = "configure saradc fsm internal parameter base on test\n\nRead-write, reset value `0x00ff_0808`. Fields: [`R`](fsm_wait::R), [`W`](fsm_wait::W)."]
pub type FSM_WAIT = crate::Reg<fsm_wait::FSM_WAIT_SPEC>;
#[doc = "configure saradc fsm internal parameter base on test"]
pub mod fsm_wait;
#[doc = "digital adc1 status\n\nRead-only, reset value `0`. Fields: [`R`](sar1_status::R)."]
pub type SAR1_STATUS = crate::Reg<sar1_status::SAR1_STATUS_SPEC>;
#[doc = "digital adc1 status"]
pub mod sar1_status;
#[doc = "digital adc2 status\n\nRead-only, reset value `0`. Fields: [`R`](sar2_status::R)."]
pub type SAR2_STATUS = crate::Reg<sar2_status::SAR2_STATUS_SPEC>;
#[doc = "digital adc2 status"]
pub mod sar2_status;
#[doc = "item 0 ~ 3 for pattern table 1 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar1_patt_tab1::R), [`W`](sar1_patt_tab1::W)."]
pub type SAR1_PATT_TAB1 = crate::Reg<sar1_patt_tab1::SAR1_PATT_TAB1_SPEC>;
#[doc = "item 0 ~ 3 for pattern table 1 (each item one byte)"]
pub mod sar1_patt_tab1;
#[doc = "Item 4 ~ 7 for pattern table 1 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar1_patt_tab2::R), [`W`](sar1_patt_tab2::W)."]
pub type SAR1_PATT_TAB2 = crate::Reg<sar1_patt_tab2::SAR1_PATT_TAB2_SPEC>;
#[doc = "Item 4 ~ 7 for pattern table 1 (each item one byte)"]
pub mod sar1_patt_tab2;
#[doc = "Item 8 ~ 11 for pattern table 1 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar1_patt_tab3::R), [`W`](sar1_patt_tab3::W)."]
pub type SAR1_PATT_TAB3 = crate::Reg<sar1_patt_tab3::SAR1_PATT_TAB3_SPEC>;
#[doc = "Item 8 ~ 11 for pattern table 1 (each item one byte)"]
pub mod sar1_patt_tab3;
#[doc = "Item 12 ~ 15 for pattern table 1 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar1_patt_tab4::R), [`W`](sar1_patt_tab4::W)."]
pub type SAR1_PATT_TAB4 = crate::Reg<sar1_patt_tab4::SAR1_PATT_TAB4_SPEC>;
#[doc = "Item 12 ~ 15 for pattern table 1 (each item one byte)"]
pub mod sar1_patt_tab4;
#[doc = "item 0 ~ 3 for pattern table 2 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar2_patt_tab1::R), [`W`](sar2_patt_tab1::W)."]
pub type SAR2_PATT_TAB1 = crate::Reg<sar2_patt_tab1::SAR2_PATT_TAB1_SPEC>;
#[doc = "item 0 ~ 3 for pattern table 2 (each item one byte)"]
pub mod sar2_patt_tab1;
#[doc = "Item 4 ~ 7 for pattern table 2 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar2_patt_tab2::R), [`W`](sar2_patt_tab2::W)."]
pub type SAR2_PATT_TAB2 = crate::Reg<sar2_patt_tab2::SAR2_PATT_TAB2_SPEC>;
#[doc = "Item 4 ~ 7 for pattern table 2 (each item one byte)"]
pub mod sar2_patt_tab2;
#[doc = "Item 8 ~ 11 for pattern table 2 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar2_patt_tab3::R), [`W`](sar2_patt_tab3::W)."]
pub type SAR2_PATT_TAB3 = crate::Reg<sar2_patt_tab3::SAR2_PATT_TAB3_SPEC>;
#[doc = "Item 8 ~ 11 for pattern table 2 (each item one byte)"]
pub mod sar2_patt_tab3;
#[doc = "Item 12 ~ 15 for pattern table 2 (each item one byte)\n\nRead-write, reset value `0x0f0f_0f0f`. Fields: [`R`](sar2_patt_tab4::R), [`W`](sar2_patt_tab4::W)."]
pub type SAR2_PATT_TAB4 = crate::Reg<sar2_patt_tab4::SAR2_PATT_TAB4_SPEC>;
#[doc = "Item 12 ~ 15 for pattern table 2 (each item one byte)"]
pub mod sar2_patt_tab4;
#[doc = "Configure the settings of DIG ADC2 arbiter\n\nRead-write, reset value `0x0900`. Fields: [`R`](arb_ctrl::R), [`W`](arb_ctrl::W)."]
pub type ARB_CTRL = crate::Reg<arb_ctrl::ARB_CTRL_SPEC>;
#[doc = "Configure the settings of DIG ADC2 arbiter"]
pub mod arb_ctrl;
#[doc = "Configure the settings of DIG ADC2 filter\n\nRead-write, reset value `0x2040_0000`. Fields: [`R`](filter_ctrl::R), [`W`](filter_ctrl::W)."]
pub type FILTER_CTRL = crate::Reg<filter_ctrl::FILTER_CTRL_SPEC>;
#[doc = "Configure the settings of DIG ADC2 filter"]
pub mod filter_ctrl;
#[doc = "Data status of DIG ADC2 filter\n\nRead-only, reset value `0`. Fields: [`R`](filter_status::R)."]
pub type FILTER_STATUS = crate::Reg<filter_status::FILTER_STATUS_SPEC>;
#[doc = "Data status of DIG ADC2 filter"]
pub mod filter_status;
#[doc = "Configure monitor threshold for DIG ADC2\n\nRead-write, reset value `0`. Fields: [`R`](thres_ctrl::R), [`W`](thres_ctrl::W)."]
pub type THRES_CTRL = crate::Reg<thres_ctrl::THRES_CTRL_SPEC>;
#[doc = "Configure monitor threshold for DIG ADC2"]
pub mod thres_ctrl;
#[doc = "Enable DIG ADC interrupts\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Enable DIG ADC interrupts"]
pub mod int_ena;
#[doc = "DIG ADC interrupt raw bits\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "DIG ADC interrupt raw bits"]
pub mod int_raw;
#[doc = "DIG ADC interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "DIG ADC interrupt status"]
pub mod int_st;
#[doc = "Clear DIG ADC interrupts\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Clear DIG ADC interrupts"]
pub mod int_clr;
#[doc = "Configure digital ADC DMA path\n\nRead-write, reset value `0xff`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "Configure digital ADC DMA path"]
pub mod dma_conf;
#[doc = "Configure DIG ADC clock\n\nRead-write, reset value `0x04`. Fields: [`R`](clkm_conf::R), [`W`](clkm_conf::W)."]
pub type CLKM_CONF = crate::Reg<clkm_conf::CLKM_CONF_SPEC>;
#[doc = "Configure DIG ADC clock"]
pub mod clkm_conf;
#[doc = "Configure DAC settings\n\nRead-write, reset value `0x2064`. Fields: [`R`](apb_dac_ctrl::R), [`W`](apb_dac_ctrl::W)."]
pub type APB_DAC_CTRL = crate::Reg<apb_dac_ctrl::APB_DAC_CTRL_SPEC>;
#[doc = "Configure DAC settings"]
pub mod apb_dac_ctrl;
pub use crate::aes::{date as ctrl_date, DATE as CTRL_DATE};

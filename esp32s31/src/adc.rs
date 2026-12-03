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
    #[doc = "0x00 - Register"]
    #[inline(always)]
    pub const fn ctrl0(self) -> CTRL0 {
        unsafe { <CTRL0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Register"]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Register"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Register"]
    #[inline(always)]
    pub const fn filter_ctrl1(self) -> FILTER_CTRL1 {
        unsafe { <FILTER_CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Register"]
    #[inline(always)]
    pub const fn fsm_wait(self) -> FSM_WAIT {
        unsafe { <FSM_WAIT>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Register"]
    #[inline(always)]
    pub const fn sar1_status(self) -> SAR1_STATUS {
        unsafe { <SAR1_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Register"]
    #[inline(always)]
    pub const fn sar2_status(self) -> SAR2_STATUS {
        unsafe { <SAR2_STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Register"]
    #[inline(always)]
    pub const fn sar1_patt_tab1(self) -> SAR1_PATT_TAB1 {
        unsafe { <SAR1_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Register"]
    #[inline(always)]
    pub const fn sar1_patt_tab2(self) -> SAR1_PATT_TAB2 {
        unsafe { <SAR1_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Register"]
    #[inline(always)]
    pub const fn sar1_patt_tab3(self) -> SAR1_PATT_TAB3 {
        unsafe { <SAR1_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Register"]
    #[inline(always)]
    pub const fn sar1_patt_tab4(self) -> SAR1_PATT_TAB4 {
        unsafe { <SAR1_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Register"]
    #[inline(always)]
    pub const fn sar2_patt_tab1(self) -> SAR2_PATT_TAB1 {
        unsafe { <SAR2_PATT_TAB1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Register"]
    #[inline(always)]
    pub const fn sar2_patt_tab2(self) -> SAR2_PATT_TAB2 {
        unsafe { <SAR2_PATT_TAB2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Register"]
    #[inline(always)]
    pub const fn sar2_patt_tab3(self) -> SAR2_PATT_TAB3 {
        unsafe { <SAR2_PATT_TAB3>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Register"]
    #[inline(always)]
    pub const fn sar2_patt_tab4(self) -> SAR2_PATT_TAB4 {
        unsafe { <SAR2_PATT_TAB4>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Register"]
    #[inline(always)]
    pub const fn filter_ctrl0(self) -> FILTER_CTRL0 {
        unsafe { <FILTER_CTRL0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Register"]
    #[inline(always)]
    pub const fn sar1_data_status(self) -> SAR1_DATA_STATUS {
        unsafe { <SAR1_DATA_STATUS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Register"]
    #[inline(always)]
    pub const fn sar2_data_status(self) -> SAR2_DATA_STATUS {
        unsafe { <SAR2_DATA_STATUS>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Register"]
    #[inline(always)]
    pub const fn thres0_high_thres(self) -> THRES0_HIGH_THRES {
        unsafe { <THRES0_HIGH_THRES>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Register"]
    #[inline(always)]
    pub const fn thres0_low_thres(self) -> THRES0_LOW_THRES {
        unsafe { <THRES0_LOW_THRES>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Register"]
    #[inline(always)]
    pub const fn thres0_ctrl(self) -> THRES0_CTRL {
        unsafe { <THRES0_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Register"]
    #[inline(always)]
    pub const fn thres1_high_thres(self) -> THRES1_HIGH_THRES {
        unsafe { <THRES1_HIGH_THRES>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Register"]
    #[inline(always)]
    pub const fn thres1_low_thres(self) -> THRES1_LOW_THRES {
        unsafe { <THRES1_LOW_THRES>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Register"]
    #[inline(always)]
    pub const fn thres1_ctrl(self) -> THRES1_CTRL {
        unsafe { <THRES1_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Register"]
    #[inline(always)]
    pub const fn thres_ctrl(self) -> THRES_CTRL {
        unsafe { <THRES_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Register"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Register"]
    #[inline(always)]
    pub const fn ref_control(self) -> REF_CONTROL {
        unsafe { <REF_CONTROL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Register"]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Register"]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Register"]
    #[inline(always)]
    pub const fn rnd_eco_cs(self) -> RND_ECO_CS {
        unsafe { <RND_ECO_CS>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x3fc - Register"]
    #[inline(always)]
    pub const fn ctrl_date(self) -> CTRL_DATE {
        unsafe { <CTRL_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Register\n\nRead-write, reset value `0x0003_c000`. Fields: [`R`](ctrl0::R), [`W`](ctrl0::W)."]
pub type CTRL0 = crate::Reg<ctrl0::CTRL0_SPEC>;
#[doc = "Register"]
pub mod ctrl0;
#[doc = "Register\n\nRead-write, reset value `0x0003_c000`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "Register"]
pub mod ctrl1;
#[doc = "Register\n\nRead-write, reset value `0xa000`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "Register"]
pub mod ctrl2;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](filter_ctrl1::R), [`W`](filter_ctrl1::W)."]
pub type FILTER_CTRL1 = crate::Reg<filter_ctrl1::FILTER_CTRL1_SPEC>;
#[doc = "Register"]
pub mod filter_ctrl1;
#[doc = "Register\n\nRead-write, reset value `0x88`. Fields: [`R`](fsm_wait::R), [`W`](fsm_wait::W)."]
pub type FSM_WAIT = crate::Reg<fsm_wait::FSM_WAIT_SPEC>;
#[doc = "Register"]
pub mod fsm_wait;
#[doc = "Register\n\nRead-only, reset value `0`. Fields: [`R`](sar1_status::R)."]
pub type SAR1_STATUS = crate::Reg<sar1_status::SAR1_STATUS_SPEC>;
#[doc = "Register"]
pub mod sar1_status;
#[doc = "Register\n\nRead-only, reset value `0`. Fields: [`R`](sar2_status::R)."]
pub type SAR2_STATUS = crate::Reg<sar2_status::SAR2_STATUS_SPEC>;
#[doc = "Register"]
pub mod sar2_status;
#[doc = "Register\n\nRead-write, reset value `0x00f0_0000`. Fields: [`R`](sar1_patt_tab1::R), [`W`](sar1_patt_tab1::W)."]
pub type SAR1_PATT_TAB1 = crate::Reg<sar1_patt_tab1::SAR1_PATT_TAB1_SPEC>;
#[doc = "Register"]
pub mod sar1_patt_tab1;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab2::R), [`W`](sar1_patt_tab2::W)."]
pub type SAR1_PATT_TAB2 = crate::Reg<sar1_patt_tab2::SAR1_PATT_TAB2_SPEC>;
#[doc = "Register"]
pub mod sar1_patt_tab2;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab3::R), [`W`](sar1_patt_tab3::W)."]
pub type SAR1_PATT_TAB3 = crate::Reg<sar1_patt_tab3::SAR1_PATT_TAB3_SPEC>;
#[doc = "Register"]
pub mod sar1_patt_tab3;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar1_patt_tab4::R), [`W`](sar1_patt_tab4::W)."]
pub type SAR1_PATT_TAB4 = crate::Reg<sar1_patt_tab4::SAR1_PATT_TAB4_SPEC>;
#[doc = "Register"]
pub mod sar1_patt_tab4;
#[doc = "Register\n\nRead-write, reset value `0x00f0_0000`. Fields: [`R`](sar2_patt_tab1::R), [`W`](sar2_patt_tab1::W)."]
pub type SAR2_PATT_TAB1 = crate::Reg<sar2_patt_tab1::SAR2_PATT_TAB1_SPEC>;
#[doc = "Register"]
pub mod sar2_patt_tab1;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab2::R), [`W`](sar2_patt_tab2::W)."]
pub type SAR2_PATT_TAB2 = crate::Reg<sar2_patt_tab2::SAR2_PATT_TAB2_SPEC>;
#[doc = "Register"]
pub mod sar2_patt_tab2;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab3::R), [`W`](sar2_patt_tab3::W)."]
pub type SAR2_PATT_TAB3 = crate::Reg<sar2_patt_tab3::SAR2_PATT_TAB3_SPEC>;
#[doc = "Register"]
pub mod sar2_patt_tab3;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](sar2_patt_tab4::R), [`W`](sar2_patt_tab4::W)."]
pub type SAR2_PATT_TAB4 = crate::Reg<sar2_patt_tab4::SAR2_PATT_TAB4_SPEC>;
#[doc = "Register"]
pub mod sar2_patt_tab4;
#[doc = "Register\n\nRead-write, reset value `0x006b_4000`. Fields: [`R`](filter_ctrl0::R), [`W`](filter_ctrl0::W)."]
pub type FILTER_CTRL0 = crate::Reg<filter_ctrl0::FILTER_CTRL0_SPEC>;
#[doc = "Register"]
pub mod filter_ctrl0;
#[doc = "Register\n\nRead-only, reset value `0`. Fields: [`R`](sar1_data_status::R)."]
pub type SAR1_DATA_STATUS = crate::Reg<sar1_data_status::SAR1_DATA_STATUS_SPEC>;
#[doc = "Register"]
pub mod sar1_data_status;
#[doc = "Register\n\nRead-only, reset value `0`. Fields: [`R`](sar2_data_status::R)."]
pub type SAR2_DATA_STATUS = crate::Reg<sar2_data_status::SAR2_DATA_STATUS_SPEC>;
#[doc = "Register"]
pub mod sar2_data_status;
#[doc = "Register\n\nRead-write, reset value `0xff`. Fields: [`R`](thres0_high_thres::R), [`W`](thres0_high_thres::W)."]
pub type THRES0_HIGH_THRES = crate::Reg<thres0_high_thres::THRES0_HIGH_THRES_SPEC>;
#[doc = "Register"]
pub mod thres0_high_thres;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](thres0_low_thres::R), [`W`](thres0_low_thres::W)."]
pub type THRES0_LOW_THRES = crate::Reg<thres0_low_thres::THRES0_LOW_THRES_SPEC>;
#[doc = "Register"]
pub mod thres0_low_thres;
#[doc = "Register\n\nRead-write, reset value `0x0d`. Fields: [`R`](thres0_ctrl::R), [`W`](thres0_ctrl::W)."]
pub type THRES0_CTRL = crate::Reg<thres0_ctrl::THRES0_CTRL_SPEC>;
#[doc = "Register"]
pub mod thres0_ctrl;
#[doc = "Register\n\nRead-write, reset value `0xff`. Fields: [`R`](thres1_high_thres::R), [`W`](thres1_high_thres::W)."]
pub type THRES1_HIGH_THRES = crate::Reg<thres1_high_thres::THRES1_HIGH_THRES_SPEC>;
#[doc = "Register"]
pub mod thres1_high_thres;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](thres1_low_thres::R), [`W`](thres1_low_thres::W)."]
pub type THRES1_LOW_THRES = crate::Reg<thres1_low_thres::THRES1_LOW_THRES_SPEC>;
#[doc = "Register"]
pub mod thres1_low_thres;
#[doc = "Register\n\nRead-write, reset value `0x0d`. Fields: [`R`](thres1_ctrl::R), [`W`](thres1_ctrl::W)."]
pub type THRES1_CTRL = crate::Reg<thres1_ctrl::THRES1_CTRL_SPEC>;
#[doc = "Register"]
pub mod thres1_ctrl;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](thres_ctrl::R), [`W`](thres_ctrl::W)."]
pub type THRES_CTRL = crate::Reg<thres_ctrl::THRES_CTRL_SPEC>;
#[doc = "Register"]
pub mod thres_ctrl;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Register"]
pub mod int_ena;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Register"]
pub mod int_raw;
#[doc = "Register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Register"]
pub mod int_st;
#[doc = "Register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Register"]
pub mod int_clr;
#[doc = "Register\n\nRead-write, reset value `0xff`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "Register"]
pub mod dma_conf;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](ref_control::R), [`W`](ref_control::W)."]
pub type REF_CONTROL = crate::Reg<ref_control::REF_CONTROL_SPEC>;
#[doc = "Register"]
pub mod ref_control;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "Register"]
pub mod rnd_eco_low;
#[doc = "Register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "Register"]
pub mod rnd_eco_high;
#[doc = "Register\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_cs::R), [`W`](rnd_eco_cs::W)."]
pub type RND_ECO_CS = crate::Reg<rnd_eco_cs::RND_ECO_CS_SPEC>;
#[doc = "Register"]
pub mod rnd_eco_cs;
#[doc = "Register\n\nRead-write, reset value `0x0250_8220`. Fields: [`R`](ctrl_date::R), [`W`](ctrl_date::W)."]
pub type CTRL_DATE = crate::Reg<ctrl_date::CTRL_DATE_SPEC>;
#[doc = "Register"]
pub mod ctrl_date;

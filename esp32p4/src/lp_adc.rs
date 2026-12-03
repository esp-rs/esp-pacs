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
    #[doc = "0x00 - Control the read operation of ADC1."]
    #[inline(always)]
    pub const fn reader1_ctrl(self) -> READER1_CTRL {
        unsafe { <READER1_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - N/A"]
    #[inline(always)]
    pub const fn reader1_status(self) -> READER1_STATUS {
        unsafe { <READER1_STATUS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - N/A"]
    #[inline(always)]
    pub const fn meas1_ctrl1(self) -> MEAS1_CTRL1 {
        unsafe { <MEAS1_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ADC1 configuration registers."]
    #[inline(always)]
    pub const fn meas1_ctrl2(self) -> MEAS1_CTRL2 {
        unsafe { <MEAS1_CTRL2>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SAR ADC1 MUX register."]
    #[inline(always)]
    pub const fn meas1_mux(self) -> MEAS1_MUX {
        unsafe { <MEAS1_MUX>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ADC1 attenuation registers."]
    #[inline(always)]
    pub const fn atten1(self) -> ATTEN1 {
        unsafe { <ATTEN1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - N/A"]
    #[inline(always)]
    pub const fn amp_ctrl1(self) -> AMP_CTRL1 {
        unsafe { <AMP_CTRL1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - N/A"]
    #[inline(always)]
    pub const fn amp_ctrl2(self) -> AMP_CTRL2 {
        unsafe { <AMP_CTRL2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - N/A"]
    #[inline(always)]
    pub const fn amp_ctrl3(self) -> AMP_CTRL3 {
        unsafe { <AMP_CTRL3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Control the read operation of ADC2."]
    #[inline(always)]
    pub const fn reader2_ctrl(self) -> READER2_CTRL {
        unsafe { <READER2_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - N/A"]
    #[inline(always)]
    pub const fn reader2_status(self) -> READER2_STATUS {
        unsafe { <READER2_STATUS>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - ADC2 configuration registers."]
    #[inline(always)]
    pub const fn meas2_ctrl1(self) -> MEAS2_CTRL1 {
        unsafe { <MEAS2_CTRL1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - ADC2 configuration registers."]
    #[inline(always)]
    pub const fn meas2_ctrl2(self) -> MEAS2_CTRL2 {
        unsafe { <MEAS2_CTRL2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SAR ADC2 MUX register."]
    #[inline(always)]
    pub const fn meas2_mux(self) -> MEAS2_MUX {
        unsafe { <MEAS2_MUX>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - ADC1 attenuation registers."]
    #[inline(always)]
    pub const fn atten2(self) -> ATTEN2 {
        unsafe { <ATTEN2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - In sleep, force to use rtc to control ADC"]
    #[inline(always)]
    pub const fn force_wpd_sar(self) -> FORCE_WPD_SAR {
        unsafe { <FORCE_WPD_SAR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - N/A"]
    #[inline(always)]
    pub const fn meas_status(self) -> MEAS_STATUS {
        unsafe { <MEAS_STATUS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - N/A"]
    #[inline(always)]
    pub const fn reg_clken(self) -> REG_CLKEN {
        unsafe { <REG_CLKEN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Interrupt raw registers."]
    #[inline(always)]
    pub const fn cocpu_int_raw(self) -> COCPU_INT_RAW {
        unsafe { <COCPU_INT_RAW>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Interrupt enable registers."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Interrupt status registers."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Interrupt clear registers."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Interrupt enable assert registers."]
    #[inline(always)]
    pub const fn int_ena_w1ts(self) -> INT_ENA_W1TS {
        unsafe { <INT_ENA_W1TS>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Interrupt enable deassert registers."]
    #[inline(always)]
    pub const fn int_ena_w1tc(self) -> INT_ENA_W1TC {
        unsafe { <INT_ENA_W1TC>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ADC1 wakeup configuration registers."]
    #[inline(always)]
    pub const fn wakeup1(self) -> WAKEUP1 {
        unsafe { <WAKEUP1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ADC2 wakeup configuration registers."]
    #[inline(always)]
    pub const fn wakeup2(self) -> WAKEUP2 {
        unsafe { <WAKEUP2>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Wakeup source select register."]
    #[inline(always)]
    pub const fn wakeup_sel(self) -> WAKEUP_SEL {
        unsafe { <WAKEUP_SEL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Hardware automatic sampling registers for wakeup function."]
    #[inline(always)]
    pub const fn sar1_hw_wakeup(self) -> SAR1_HW_WAKEUP {
        unsafe { <SAR1_HW_WAKEUP>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Hardware automatic sampling registers for wakeup function."]
    #[inline(always)]
    pub const fn sar2_hw_wakeup(self) -> SAR2_HW_WAKEUP {
        unsafe { <SAR2_HW_WAKEUP>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_cs(self) -> RND_ECO_CS {
        unsafe { <RND_ECO_CS>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
}
#[doc = "Control the read operation of ADC1.\n\nRead-write, reset value `0x2004_0002`. Fields: [`R`](reader1_ctrl::R), [`W`](reader1_ctrl::W)."]
pub type READER1_CTRL = crate::Reg<reader1_ctrl::READER1_CTRL_SPEC>;
#[doc = "Control the read operation of ADC1."]
pub mod reader1_ctrl;
#[doc = "N/A\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](reader1_status::R)."]
pub type READER1_STATUS = crate::Reg<reader1_status::READER1_STATUS_SPEC>;
#[doc = "N/A"]
pub mod reader1_status;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](meas1_ctrl1::R), [`W`](meas1_ctrl1::W)."]
pub type MEAS1_CTRL1 = crate::Reg<meas1_ctrl1::MEAS1_CTRL1_SPEC>;
#[doc = "N/A"]
pub mod meas1_ctrl1;
#[doc = "ADC1 configuration registers.\n\nRead-write, reset value `0`. Fields: [`R`](meas1_ctrl2::R), [`W`](meas1_ctrl2::W)."]
pub type MEAS1_CTRL2 = crate::Reg<meas1_ctrl2::MEAS1_CTRL2_SPEC>;
#[doc = "ADC1 configuration registers."]
pub mod meas1_ctrl2;
#[doc = "SAR ADC1 MUX register.\n\nRead-write, reset value `0`. Fields: [`R`](meas1_mux::R), [`W`](meas1_mux::W)."]
pub type MEAS1_MUX = crate::Reg<meas1_mux::MEAS1_MUX_SPEC>;
#[doc = "SAR ADC1 MUX register."]
pub mod meas1_mux;
#[doc = "ADC1 attenuation registers.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](atten1::R), [`W`](atten1::W)."]
pub type ATTEN1 = crate::Reg<atten1::ATTEN1_SPEC>;
#[doc = "ADC1 attenuation registers."]
pub mod atten1;
#[doc = "N/A\n\nRead-write, reset value `0x000a_000a`. Fields: [`R`](amp_ctrl1::R), [`W`](amp_ctrl1::W)."]
pub type AMP_CTRL1 = crate::Reg<amp_ctrl1::AMP_CTRL1_SPEC>;
#[doc = "N/A"]
pub mod amp_ctrl1;
#[doc = "N/A\n\nRead-write, reset value `0x000a_0000`. Fields: [`R`](amp_ctrl2::R), [`W`](amp_ctrl2::W)."]
pub type AMP_CTRL2 = crate::Reg<amp_ctrl2::AMP_CTRL2_SPEC>;
#[doc = "N/A"]
pub mod amp_ctrl2;
#[doc = "N/A\n\nRead-write, reset value `0x0073_38f3`. Fields: [`R`](amp_ctrl3::R), [`W`](amp_ctrl3::W)."]
pub type AMP_CTRL3 = crate::Reg<amp_ctrl3::AMP_CTRL3_SPEC>;
#[doc = "N/A"]
pub mod amp_ctrl3;
#[doc = "Control the read operation of ADC2.\n\nRead-write, reset value `0x4005_0002`. Fields: [`R`](reader2_ctrl::R), [`W`](reader2_ctrl::W)."]
pub type READER2_CTRL = crate::Reg<reader2_ctrl::READER2_CTRL_SPEC>;
#[doc = "Control the read operation of ADC2."]
pub mod reader2_ctrl;
#[doc = "N/A\n\nRead-only, reset value `0`. Fields: [`R`](reader2_status::R)."]
pub type READER2_STATUS = crate::Reg<reader2_status::READER2_STATUS_SPEC>;
#[doc = "N/A"]
pub mod reader2_status;
#[doc = "ADC2 configuration registers.\n\nRead-write, reset value `0x0702_0200`. Fields: [`R`](meas2_ctrl1::R), [`W`](meas2_ctrl1::W)."]
pub type MEAS2_CTRL1 = crate::Reg<meas2_ctrl1::MEAS2_CTRL1_SPEC>;
#[doc = "ADC2 configuration registers."]
pub mod meas2_ctrl1;
#[doc = "ADC2 configuration registers.\n\nRead-write, reset value `0`. Fields: [`R`](meas2_ctrl2::R), [`W`](meas2_ctrl2::W)."]
pub type MEAS2_CTRL2 = crate::Reg<meas2_ctrl2::MEAS2_CTRL2_SPEC>;
#[doc = "ADC2 configuration registers."]
pub mod meas2_ctrl2;
#[doc = "SAR ADC2 MUX register.\n\nRead-write, reset value `0`. Fields: [`R`](meas2_mux::R), [`W`](meas2_mux::W)."]
pub type MEAS2_MUX = crate::Reg<meas2_mux::MEAS2_MUX_SPEC>;
#[doc = "SAR ADC2 MUX register."]
pub mod meas2_mux;
#[doc = "ADC1 attenuation registers.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](atten2::R), [`W`](atten2::W)."]
pub type ATTEN2 = crate::Reg<atten2::ATTEN2_SPEC>;
#[doc = "ADC1 attenuation registers."]
pub mod atten2;
#[doc = "In sleep, force to use rtc to control ADC\n\nRead-write, reset value `0`. Fields: [`R`](force_wpd_sar::R), [`W`](force_wpd_sar::W)."]
pub type FORCE_WPD_SAR = crate::Reg<force_wpd_sar::FORCE_WPD_SAR_SPEC>;
#[doc = "In sleep, force to use rtc to control ADC"]
pub mod force_wpd_sar;
#[doc = "N/A\n\nRead-only, reset value `0`. Fields: [`R`](meas_status::R)."]
pub type MEAS_STATUS = crate::Reg<meas_status::MEAS_STATUS_SPEC>;
#[doc = "N/A"]
pub mod meas_status;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](reg_clken::R), [`W`](reg_clken::W)."]
pub type REG_CLKEN = crate::Reg<reg_clken::REG_CLKEN_SPEC>;
#[doc = "N/A"]
pub mod reg_clken;
#[doc = "Interrupt raw registers.\n\nRead-write, reset value `0`. Fields: [`R`](cocpu_int_raw::R), [`W`](cocpu_int_raw::W)."]
pub type COCPU_INT_RAW = crate::Reg<cocpu_int_raw::COCPU_INT_RAW_SPEC>;
#[doc = "Interrupt raw registers."]
pub mod cocpu_int_raw;
#[doc = "Interrupt enable registers.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable registers."]
pub mod int_ena;
#[doc = "Interrupt status registers.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt status registers."]
pub mod int_st;
#[doc = "Interrupt clear registers.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear registers."]
pub mod int_clr;
#[doc = "Interrupt enable assert registers.\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_w1ts::W)."]
pub type INT_ENA_W1TS = crate::Reg<int_ena_w1ts::INT_ENA_W1TS_SPEC>;
#[doc = "Interrupt enable assert registers."]
pub mod int_ena_w1ts;
#[doc = "Interrupt enable deassert registers.\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_w1tc::W)."]
pub type INT_ENA_W1TC = crate::Reg<int_ena_w1tc::INT_ENA_W1TC_SPEC>;
#[doc = "Interrupt enable deassert registers."]
pub mod int_ena_w1tc;
#[doc = "ADC1 wakeup configuration registers.\n\nRead-write, reset value `0x03ff_c000`. Fields: [`R`](wakeup1::R), [`W`](wakeup1::W)."]
pub type WAKEUP1 = crate::Reg<wakeup1::WAKEUP1_SPEC>;
#[doc = "ADC1 wakeup configuration registers."]
pub mod wakeup1;
#[doc = "ADC2 wakeup configuration registers.\n\nRead-write, reset value `0x03ff_c000`. Fields: [`R`](wakeup2::R), [`W`](wakeup2::W)."]
pub type WAKEUP2 = crate::Reg<wakeup2::WAKEUP2_SPEC>;
#[doc = "ADC2 wakeup configuration registers."]
pub mod wakeup2;
#[doc = "Wakeup source select register.\n\nRead-write, reset value `0`. Fields: [`R`](wakeup_sel::R), [`W`](wakeup_sel::W)."]
pub type WAKEUP_SEL = crate::Reg<wakeup_sel::WAKEUP_SEL_SPEC>;
#[doc = "Wakeup source select register."]
pub mod wakeup_sel;
#[doc = "Hardware automatic sampling registers for wakeup function.\n\nRead-write, reset value `0xc8`. Fields: [`R`](sar1_hw_wakeup::R), [`W`](sar1_hw_wakeup::W)."]
pub type SAR1_HW_WAKEUP = crate::Reg<sar1_hw_wakeup::SAR1_HW_WAKEUP_SPEC>;
#[doc = "Hardware automatic sampling registers for wakeup function."]
pub mod sar1_hw_wakeup;
#[doc = "Hardware automatic sampling registers for wakeup function.\n\nRead-write, reset value `0xc8`. Fields: [`R`](sar2_hw_wakeup::R), [`W`](sar2_hw_wakeup::W)."]
pub type SAR2_HW_WAKEUP = crate::Reg<sar2_hw_wakeup::SAR2_HW_WAKEUP_SPEC>;
#[doc = "Hardware automatic sampling registers for wakeup function."]
pub mod sar2_hw_wakeup;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_low;
#[doc = "N/A\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_high;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_cs::R), [`W`](rnd_eco_cs::W)."]
pub type RND_ECO_CS = crate::Reg<rnd_eco_cs::RND_ECO_CS_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_cs;

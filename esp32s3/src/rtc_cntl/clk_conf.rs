#[doc = "Register `CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "CK8M_D256_OUT divider. 00: div128, 01: div256, 10: div512, 11: div1024.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CK8M_DIV {
    #[doc = "0: Divide RC_FAST_CLK by 128."]
    Div128  = 0,
    #[doc = "1: Divide RC_FAST_CLK by 256."]
    Div256  = 1,
    #[doc = "2: Divide RC_FAST_CLK by 512."]
    Div512  = 2,
    #[doc = "3: Divide RC_FAST_CLK by 1024."]
    Div1024 = 3,
}
impl From<CK8M_DIV> for u8 {
    #[inline(always)]
    fn from(variant: CK8M_DIV) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CK8M_DIV {
    type Ux = u8;
}
impl crate::IsEnum for CK8M_DIV {}
impl crate::FieldReader<CK8M_DIV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CK8M_DIV {
        match self.bits {
            0 => CK8M_DIV::Div128,
            1 => CK8M_DIV::Div256,
            2 => CK8M_DIV::Div512,
            3 => CK8M_DIV::Div1024,
            _ => unreachable!(),
        }
    }
    #[doc = "Divide RC_FAST_CLK by 128."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == CK8M_DIV::Div128
    }
    #[doc = "Divide RC_FAST_CLK by 256."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == CK8M_DIV::Div256
    }
    #[doc = "Divide RC_FAST_CLK by 512."]
    #[inline(always)]
    pub fn is_div512(&self) -> bool {
        *self == CK8M_DIV::Div512
    }
    #[doc = "Divide RC_FAST_CLK by 1024."]
    #[inline(always)]
    pub fn is_div1024(&self) -> bool {
        *self == CK8M_DIV::Div1024
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CK8M_DIV, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divide RC_FAST_CLK by 128."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut REG::W {
        self.variant(CK8M_DIV::Div128)
    }
    #[doc = "Divide RC_FAST_CLK by 256."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut REG::W {
        self.variant(CK8M_DIV::Div256)
    }
    #[doc = "Divide RC_FAST_CLK by 512."]
    #[inline(always)]
    pub fn div512(self) -> &'a mut REG::W {
        self.variant(CK8M_DIV::Div512)
    }
    #[doc = "Divide RC_FAST_CLK by 1024."]
    #[inline(always)]
    pub fn div1024(self) -> &'a mut REG::W {
        self.variant(CK8M_DIV::Div1024)
    }
}
#[doc = "fast_clk_rtc sel. 0: XTAL div 4, 1: CK8M\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FAST_CLK_RTC_SEL {
    #[doc = "0: XTAL_DIV_CLK (XTAL_CLK / 2)."]
    XtalD2 = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
}
impl From<FAST_CLK_RTC_SEL> for bool {
    #[inline(always)]
    fn from(variant: FAST_CLK_RTC_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<FAST_CLK_RTC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> FAST_CLK_RTC_SEL {
        match self.bits {
            false => FAST_CLK_RTC_SEL::XtalD2,
            true => FAST_CLK_RTC_SEL::RcFast,
        }
    }
    #[doc = "XTAL_DIV_CLK (XTAL_CLK / 2)."]
    #[inline(always)]
    pub fn is_xtal_d2(&self) -> bool {
        *self == FAST_CLK_RTC_SEL::XtalD2
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == FAST_CLK_RTC_SEL::RcFast
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, FAST_CLK_RTC_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_DIV_CLK (XTAL_CLK / 2)."]
    #[inline(always)]
    pub fn xtal_d2(self) -> &'a mut REG::W {
        self.variant(FAST_CLK_RTC_SEL::XtalD2)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(FAST_CLK_RTC_SEL::RcFast)
    }
}
#[doc = "select slow clock\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ANA_CLK_RTC_SEL {
    #[doc = "0: RC_SLOW_CLK."]
    RcSlow    = 0,
    #[doc = "1: XTAL32K_CLK."]
    Xtal32k   = 1,
    #[doc = "2: RC_FAST_D256_CLK (RC_FAST_CLK divided by CK8M_DIV)."]
    RcFastDiv = 2,
}
impl From<ANA_CLK_RTC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: ANA_CLK_RTC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ANA_CLK_RTC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for ANA_CLK_RTC_SEL {}
impl crate::FieldReader<ANA_CLK_RTC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ANA_CLK_RTC_SEL> {
        match self.bits {
            0 => Some(ANA_CLK_RTC_SEL::RcSlow),
            1 => Some(ANA_CLK_RTC_SEL::Xtal32k),
            2 => Some(ANA_CLK_RTC_SEL::RcFastDiv),
            _ => None,
        }
    }
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn is_rc_slow(&self) -> bool {
        *self == ANA_CLK_RTC_SEL::RcSlow
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn is_xtal32k(&self) -> bool {
        *self == ANA_CLK_RTC_SEL::Xtal32k
    }
    #[doc = "RC_FAST_D256_CLK (RC_FAST_CLK divided by CK8M_DIV)."]
    #[inline(always)]
    pub fn is_rc_fast_div(&self) -> bool {
        *self == ANA_CLK_RTC_SEL::RcFastDiv
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ANA_CLK_RTC_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn rc_slow(self) -> &'a mut REG::W {
        self.variant(ANA_CLK_RTC_SEL::RcSlow)
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn xtal32k(self) -> &'a mut REG::W {
        self.variant(ANA_CLK_RTC_SEL::Xtal32k)
    }
    #[doc = "RC_FAST_D256_CLK (RC_FAST_CLK divided by CK8M_DIV)."]
    #[inline(always)]
    pub fn rc_fast_div(self) -> &'a mut REG::W {
        self.variant(ANA_CLK_RTC_SEL::RcFastDiv)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 1 - force efuse clk gating"]
    #[inline(always)]
    pub fn efuse_clk_force_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - force efuse clk nogating"]
    #[inline(always)]
    pub fn efuse_clk_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - used to sync reg_ck8m_div_sel bus. Clear vld before set reg_ck8m_div_sel, then set vld to actually switch the clk"]
    #[inline(always)]
    pub fn ck8m_div_sel_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - CK8M_D256_OUT divider. 00: div128, 01: div256, 10: div512, 11: div1024."]
    #[inline(always)]
    pub fn ck8m_div(&self) -> crate::FieldReader<CK8M_DIV> {
        <crate::FieldReader<CK8M_DIV>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - disable CK8M and CK8M_D256_OUT"]
    #[inline(always)]
    pub fn enb_ck8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1: CK8M_D256_OUT is actually CK8M, 0: CK8M_D256_OUT is CK8M divided by 256"]
    #[inline(always)]
    pub fn enb_ck8m_div(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - enable CK_XTAL_32K for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_xtal32k_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - enable CK8M_D256_OUT for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_d256_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - enable CK8M for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 12:14 - divider = reg_ck8m_div_sel + 1"]
    #[inline(always)]
    pub fn ck8m_div_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - XTAL force no gating during sleep"]
    #[inline(always)]
    pub fn xtal_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - CK8M force no gating during sleep"]
    #[inline(always)]
    pub fn ck8m_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:24 - CK8M_DFREQ"]
    #[inline(always)]
    pub fn ck8m_dfreq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0xff) as u8)
    }
    #[doc = "Bit 25 - CK8M force power down"]
    #[inline(always)]
    pub fn ck8m_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - CK8M force power up"]
    #[inline(always)]
    pub fn ck8m_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - force global xtal gating"]
    #[inline(always)]
    pub fn xtal_global_force_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - force global xtal no gating"]
    #[inline(always)]
    pub fn xtal_global_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - fast_clk_rtc sel. 0: XTAL div 4, 1: CK8M"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&self) -> crate::BitReader<FAST_CLK_RTC_SEL> {
        <crate::BitReader<FAST_CLK_RTC_SEL>>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - select slow clock"]
    #[inline(always)]
    pub fn ana_clk_rtc_sel(&self) -> crate::FieldReader<ANA_CLK_RTC_SEL> {
        <crate::FieldReader<ANA_CLK_RTC_SEL>>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - force efuse clk gating"]
    #[inline(always)]
    pub fn efuse_clk_force_gating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - force efuse clk nogating"]
    #[inline(always)]
    pub fn efuse_clk_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - used to sync reg_ck8m_div_sel bus. Clear vld before set reg_ck8m_div_sel, then set vld to actually switch the clk"]
    #[inline(always)]
    pub fn ck8m_div_sel_vld(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - CK8M_D256_OUT divider. 00: div128, 01: div256, 10: div512, 11: div1024."]
    #[inline(always)]
    pub fn ck8m_div(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 2, CK8M_DIV, crate::Safe> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 2, CK8M_DIV, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bit 6 - disable CK8M and CK8M_D256_OUT"]
    #[inline(always)]
    pub fn enb_ck8m(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1: CK8M_D256_OUT is actually CK8M, 0: CK8M_D256_OUT is CK8M divided by 256"]
    #[inline(always)]
    pub fn enb_ck8m_div(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - enable CK_XTAL_32K for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_xtal32k_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - enable CK8M_D256_OUT for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_d256_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - enable CK8M for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 12:14 - divider = reg_ck8m_div_sel + 1"]
    #[inline(always)]
    pub fn ck8m_div_sel(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15 - XTAL force no gating during sleep"]
    #[inline(always)]
    pub fn xtal_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - CK8M force no gating during sleep"]
    #[inline(always)]
    pub fn ck8m_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:24 - CK8M_DFREQ"]
    #[inline(always)]
    pub fn ck8m_dfreq(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 8>>::new(self, 17)
    }
    #[doc = "Bit 25 - CK8M force power down"]
    #[inline(always)]
    pub fn ck8m_force_pd(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - CK8M force power up"]
    #[inline(always)]
    pub fn ck8m_force_pu(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - force global xtal gating"]
    #[inline(always)]
    pub fn xtal_global_force_gating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - force global xtal no gating"]
    #[inline(always)]
    pub fn xtal_global_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - fast_clk_rtc sel. 0: XTAL div 4, 1: CK8M"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC, FAST_CLK_RTC_SEL> {
        <crate::BitWriter<'_, CLK_CONF_SPEC, FAST_CLK_RTC_SEL>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - select slow clock"]
    #[inline(always)]
    pub fn ana_clk_rtc_sel(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 2, ANA_CLK_RTC_SEL> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 2, ANA_CLK_RTC_SEL>>::new(self, 30)
    }
}
#[doc = "`CLK_CONF` register"]
pub struct CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1158_321c;
}

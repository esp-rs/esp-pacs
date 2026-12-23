#[doc = "Register `LPPERI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPPERI` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the source clk of HUK 0: 0: RC_FAST_CLK 1: XTAL_D2_CLK\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HUK_CLK_SEL {
    #[doc = "0: RC_FAST_CLK."]
    RcFast = 0,
    #[doc = "1: XTAL_D2_CLK."]
    XtalD2 = 1,
}
impl From<HUK_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: HUK_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<HUK_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> HUK_CLK_SEL {
        match self.bits {
            false => HUK_CLK_SEL::RcFast,
            true => HUK_CLK_SEL::XtalD2,
        }
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == HUK_CLK_SEL::RcFast
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn is_xtal_d2(&self) -> bool {
        *self == HUK_CLK_SEL::XtalD2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, HUK_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(HUK_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn xtal_d2(self) -> &'a mut REG::W {
        self.variant(HUK_CLK_SEL::XtalD2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 11 - Configures the source clk of HUK 0: 0: RC_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn huk_clk_sel(&self) -> crate::BitReader<HUK_CLK_SEL> {
        <crate::BitReader<HUK_CLK_SEL>>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:23 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_32k_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_slow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_fast(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 11 - Configures the source clk of HUK 0: 0: RC_FAST_CLK 1: XTAL_D2_CLK"]
    #[inline(always)]
    pub fn huk_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC, HUK_CLK_SEL> {
        <crate::BitWriter<'_, LPPERI_SPEC, HUK_CLK_SEL>>::new(self, 11)
    }
    #[doc = "Bits 12:23 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_div_num(&mut self) -> crate::FieldWriter<'_, LPPERI_SPEC, 12, u16> {
        <crate::FieldWriter<'_, LPPERI_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_32k_sel(&mut self) -> crate::FieldWriter<'_, LPPERI_SPEC, 2> {
        <crate::FieldWriter<'_, LPPERI_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_slow(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_fast(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal32k(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 29)
    }
}
#[doc = "`LPPERI` register"]
pub struct LPPERI_SPEC;
unsafe impl crate::RegisterSpec for LPPERI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800;
}

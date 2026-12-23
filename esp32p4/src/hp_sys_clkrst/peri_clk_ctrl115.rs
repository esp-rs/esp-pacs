#[doc = "Register `PERI_CLK_CTRL115` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL115` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TWAI_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
}
impl From<TWAI_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: TWAI_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TWAI_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TWAI_CLK_SRC {
        match self.bits {
            false => TWAI_CLK_SRC::Xtal,
            true => TWAI_CLK_SRC::RcFast,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TWAI_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == TWAI_CLK_SRC::RcFast
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TWAI_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TWAI_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(TWAI_CLK_SRC::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn twai0_clk_src_sel(&self) -> crate::BitReader<TWAI_CLK_SRC> {
        <crate::BitReader<TWAI_CLK_SRC>>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn twai0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn twai1_clk_src_sel(&self) -> crate::BitReader<TWAI_CLK_SRC> {
        <crate::BitReader<TWAI_CLK_SRC>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn twai1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn twai2_clk_src_sel(&self) -> crate::BitReader<TWAI_CLK_SRC> {
        <crate::BitReader<TWAI_CLK_SRC>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn twai2_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart4_sclk_div_denominator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL115_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn twai0_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn twai0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn twai1_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn twai1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn twai2_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC, TWAI_CLK_SRC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn twai2_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL115_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL115` register"]
pub struct PERI_CLK_CTRL115_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL115_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

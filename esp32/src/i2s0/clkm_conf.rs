#[doc = "Register `CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLKA_ENA {
    #[doc = "0: 160 MHz PLL_D2_CLK."]
    PllF160m = 0,
    #[doc = "1: APLL_CLK."]
    Apll     = 1,
}
impl From<CLKA_ENA> for bool {
    #[inline(always)]
    fn from(variant: CLKA_ENA) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CLKA_ENA> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLKA_ENA {
        match self.bits {
            false => CLKA_ENA::PllF160m,
            true => CLKA_ENA::Apll,
        }
    }
    #[doc = "160 MHz PLL_D2_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == CLKA_ENA::PllF160m
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == CLKA_ENA::Apll
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CLKA_ENA>
where
    REG: crate::RegisterSpec,
{
    #[doc = "160 MHz PLL_D2_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(CLKA_ENA::PllF160m)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(CLKA_ENA::Apll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:19"]
    #[inline(always)]
    pub fn clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x3f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn clka_ena(&self) -> crate::BitReader<CLKA_ENA> {
        <crate::BitReader<CLKA_ENA>>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn clkm_div_num(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn clkm_div_b(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 8)
    }
    #[doc = "Bits 14:19"]
    #[inline(always)]
    pub fn clkm_div_a(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 14)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, CLKM_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn clka_ena(&mut self) -> crate::BitWriter<'_, CLKM_CONF_SPEC, CLKA_ENA> {
        <crate::BitWriter<'_, CLKM_CONF_SPEC, CLKA_ENA>>::new(self, 21)
    }
}
#[doc = "`CLKM_CONF` register"]
pub struct CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}

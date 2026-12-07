#[doc = "Register `PERI_CLK_CTRL23` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL23` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bits 9:16 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bits 17:24 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL23_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL23_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bits 9:16 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8>>::new(self, 9)
    }
    #[doc = "Bits 17:24 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL23_SPEC, 8>>::new(self, 17)
    }
}
#[doc = "`PERI_CLK_CTRL23` register"]
pub struct PERI_CLK_CTRL23_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL23_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}

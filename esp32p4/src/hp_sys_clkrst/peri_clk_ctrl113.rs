#[doc = "Register `PERI_CLK_CTRL113` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL113` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn uart2_sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart2_sclk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart2_sclk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:25 - Reserved"]
    #[inline(always)]
    pub fn uart3_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn uart3_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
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
    pub fn uart2_sclk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart2_sclk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart2_sclk_div_denominator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:25 - Reserved"]
    #[inline(always)]
    pub fn uart3_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL113_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn uart3_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL113_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL113_SPEC>>::new(self, 26)
    }
}
#[doc = "`PERI_CLK_CTRL113` register"]
pub struct PERI_CLK_CTRL113_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL113_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_0000;
}

#[doc = "Register `XTAL32K_CLK_FACTOR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTAL32K_CLK_FACTOR` writer"]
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
    #[doc = "Bits 0:31 - Configures the divider factor for the 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_clk_factor(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures the divider factor for the 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_clk_factor(
        &mut self,
    ) -> crate::FieldWriter<'_, XTAL32K_CLK_FACTOR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, XTAL32K_CLK_FACTOR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`XTAL32K_CLK_FACTOR` register"]
pub struct XTAL32K_CLK_FACTOR_SPEC;
unsafe impl crate::RegisterSpec for XTAL32K_CLK_FACTOR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

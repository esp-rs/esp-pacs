#[doc = "Register `BB_CLK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BB_CLK` writer"]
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
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn bb_clk_freq_minus_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn bb_clk_freq_minus_1(&mut self) -> crate::FieldWriter<'_, BB_CLK_SPEC, 5> {
        <crate::FieldWriter<'_, BB_CLK_SPEC, 5>>::new(self, 0)
    }
}
#[doc = "`BB_CLK` register"]
pub struct BB_CLK_SPEC;
unsafe impl crate::RegisterSpec for BB_CLK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

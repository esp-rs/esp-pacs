#[doc = "Register `CLOCK_GATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLOCK_GATE` writer"]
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
    #[doc = "Bit 0 - Configures register clock gating. \\\\0: Support clock only when the application writes registers to save power. \\\\1:Always force the clock on for registers \\\\ This bit does't affect register access."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures register clock gating. \\\\0: Support clock only when the application writes registers to save power. \\\\1:Always force the clock on for registers \\\\ This bit does't affect register access."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLOCK_GATE_SPEC> {
        <crate::BitWriter<'_, CLOCK_GATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`CLOCK_GATE` register"]
pub struct CLOCK_GATE_SPEC;
unsafe impl crate::RegisterSpec for CLOCK_GATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}

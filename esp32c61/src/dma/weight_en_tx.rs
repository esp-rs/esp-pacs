#[doc = "Register `WEIGHT_EN_TX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WEIGHT_EN_TX` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable weight arbitration for TX.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn weight_en_tx(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether to enable weight arbitration for TX.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn weight_en_tx(&mut self) -> crate::BitWriter<'_, WEIGHT_EN_TX_SPEC> {
        <crate::BitWriter<'_, WEIGHT_EN_TX_SPEC>>::new(self, 0)
    }
}
#[doc = "`WEIGHT_EN_TX` register"]
pub struct WEIGHT_EN_TX_SPEC;
unsafe impl crate::RegisterSpec for WEIGHT_EN_TX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

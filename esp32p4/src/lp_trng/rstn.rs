#[doc = "Register `RSTN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RSTN` writer"]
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
    #[doc = "Bit 0 - enable rng system reset: 1: not reset, 0: reset"]
    #[inline(always)]
    pub fn rstn(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - enable rng system reset: 1: not reset, 0: reset"]
    #[inline(always)]
    pub fn rstn(&mut self) -> crate::BitWriter<'_, RSTN_SPEC> {
        <crate::BitWriter<'_, RSTN_SPEC>>::new(self, 0)
    }
}
#[doc = "`RSTN` register"]
pub struct RSTN_SPEC;
unsafe impl crate::RegisterSpec for RSTN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}

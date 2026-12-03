#[doc = "Register `SCRAMBLING_SEED1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCRAMBLING_SEED1` writer"]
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
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn scramble_seed_lane1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn scramble_seed_lane1(
        &mut self,
    ) -> crate::FieldWriter<'_, SCRAMBLING_SEED1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCRAMBLING_SEED1_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`SCRAMBLING_SEED1` register"]
pub struct SCRAMBLING_SEED1_SPEC;
unsafe impl crate::RegisterSpec for SCRAMBLING_SEED1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1008;
}

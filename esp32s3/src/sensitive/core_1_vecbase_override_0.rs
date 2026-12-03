#[doc = "Register `CORE_1_VECBASE_OVERRIDE_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_VECBASE_OVERRIDE_0` writer"]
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
    #[doc = "Bit 0 - Set 1 to mask world, then only world0_value will work."]
    #[inline(always)]
    pub fn core_1_vecbase_world_mask(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set 1 to mask world, then only world0_value will work."]
    #[inline(always)]
    pub fn core_1_vecbase_world_mask(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_VECBASE_OVERRIDE_0_SPEC> {
        <crate::BitWriter<'_, CORE_1_VECBASE_OVERRIDE_0_SPEC>>::new(self, 0)
    }
}
#[doc = "`CORE_1_VECBASE_OVERRIDE_0` register"]
pub struct CORE_1_VECBASE_OVERRIDE_0_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_VECBASE_OVERRIDE_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}

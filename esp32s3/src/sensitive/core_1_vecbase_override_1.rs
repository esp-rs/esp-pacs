#[doc = "Register `CORE_1_VECBASE_OVERRIDE_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_VECBASE_OVERRIDE_1` writer"]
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
    #[doc = "Bits 0:21 - world0 vecbase_override register, when core1 in world0 use this register to override vecbase register."]
    #[inline(always)]
    pub fn core_1_vecbase_override_world0_value(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bits 22:23 - Set 0x3 to sel vecbase_override to override vecbase register."]
    #[inline(always)]
    pub fn core_1_vecbase_override_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - world0 vecbase_override register, when core1 in world0 use this register to override vecbase register."]
    #[inline(always)]
    pub fn core_1_vecbase_override_world0_value(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_VECBASE_OVERRIDE_1_SPEC, 22, u32> {
        <crate::FieldWriter<'_, CORE_1_VECBASE_OVERRIDE_1_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bits 22:23 - Set 0x3 to sel vecbase_override to override vecbase register."]
    #[inline(always)]
    pub fn core_1_vecbase_override_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_VECBASE_OVERRIDE_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_VECBASE_OVERRIDE_1_SPEC, 2>>::new(self, 22)
    }
}
#[doc = "`CORE_1_VECBASE_OVERRIDE_1` register"]
pub struct CORE_1_VECBASE_OVERRIDE_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_VECBASE_OVERRIDE_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

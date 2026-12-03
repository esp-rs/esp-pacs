#[doc = "Register `DBIAS_CHANNEL3_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBIAS_CHANNEL3_SEL` writer"]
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
    #[doc = "Bits 0:16 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel3_cfg(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:16 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel3_cfg(
        &mut self,
    ) -> crate::FieldWriter<'_, DBIAS_CHANNEL3_SEL_SPEC, 17, u32> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL3_SEL_SPEC, 17, u32>>::new(self, 0)
    }
}
#[doc = "`DBIAS_CHANNEL3_SEL` register"]
pub struct DBIAS_CHANNEL3_SEL_SPEC;
unsafe impl crate::RegisterSpec for DBIAS_CHANNEL3_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

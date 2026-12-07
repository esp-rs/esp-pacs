#[doc = "Register `AF_GEN_TH_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AF_GEN_TH_CTRL` writer"]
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
    #[doc = "Bits 0:15 - this field configures min threshold when use auto_threshold"]
    #[inline(always)]
    pub fn af_gen_threshold_min(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - this field configures max threshold when use auto_threshold"]
    #[inline(always)]
    pub fn af_gen_threshold_max(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - this field configures min threshold when use auto_threshold"]
    #[inline(always)]
    pub fn af_gen_threshold_min(&mut self) -> crate::FieldWriter<'_, AF_GEN_TH_CTRL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, AF_GEN_TH_CTRL_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - this field configures max threshold when use auto_threshold"]
    #[inline(always)]
    pub fn af_gen_threshold_max(&mut self) -> crate::FieldWriter<'_, AF_GEN_TH_CTRL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, AF_GEN_TH_CTRL_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`AF_GEN_TH_CTRL` register"]
pub struct AF_GEN_TH_CTRL_SPEC;
unsafe impl crate::RegisterSpec for AF_GEN_TH_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0440_0080;
}

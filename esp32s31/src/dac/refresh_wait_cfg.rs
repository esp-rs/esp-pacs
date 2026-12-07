#[doc = "Register `REFRESH_WAIT_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REFRESH_WAIT_CFG` writer"]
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
    #[doc = "Bits 0:15 - refresh wait target for DAC PAD 0"]
    #[inline(always)]
    pub fn wait_target_refresh_pad_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - refresh wait target for DAC PAD 1"]
    #[inline(always)]
    pub fn wait_target_refresh_pad_1(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - refresh wait target for DAC PAD 0"]
    #[inline(always)]
    pub fn wait_target_refresh_pad_0(
        &mut self,
    ) -> crate::FieldWriter<'_, REFRESH_WAIT_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, REFRESH_WAIT_CFG_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - refresh wait target for DAC PAD 1"]
    #[inline(always)]
    pub fn wait_target_refresh_pad_1(
        &mut self,
    ) -> crate::FieldWriter<'_, REFRESH_WAIT_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, REFRESH_WAIT_CFG_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`REFRESH_WAIT_CFG` register"]
pub struct REFRESH_WAIT_CFG_SPEC;
unsafe impl crate::RegisterSpec for REFRESH_WAIT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_0008;
}

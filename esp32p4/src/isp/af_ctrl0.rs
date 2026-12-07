#[doc = "Register `AF_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AF_CTRL0` writer"]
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
    #[doc = "Bit 0 - this bit configures auto_update enable. when set to 1, will update sum and lum each frame"]
    #[inline(always)]
    pub fn af_auto_update(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:11 - this field configures env threshold. when both sum and lum changes larger than this value, consider environment changes and need to trigger a new autofocus. 4Bit fractional"]
    #[inline(always)]
    pub fn af_env_threshold(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:23 - this field configures environment changes detection period (frame). When set to 0, disable this function"]
    #[inline(always)]
    pub fn af_env_period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures auto_update enable. when set to 1, will update sum and lum each frame"]
    #[inline(always)]
    pub fn af_auto_update(&mut self) -> crate::BitWriter<'_, AF_CTRL0_SPEC> {
        <crate::BitWriter<'_, AF_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 4 - write 1 to this bit will update the sum and lum once"]
    #[inline(always)]
    pub fn af_manual_update(&mut self) -> crate::BitWriter<'_, AF_CTRL0_SPEC> {
        <crate::BitWriter<'_, AF_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - this field configures env threshold. when both sum and lum changes larger than this value, consider environment changes and need to trigger a new autofocus. 4Bit fractional"]
    #[inline(always)]
    pub fn af_env_threshold(&mut self) -> crate::FieldWriter<'_, AF_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, AF_CTRL0_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures environment changes detection period (frame). When set to 0, disable this function"]
    #[inline(always)]
    pub fn af_env_period(&mut self) -> crate::FieldWriter<'_, AF_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, AF_CTRL0_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`AF_CTRL0` register"]
pub struct AF_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for AF_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

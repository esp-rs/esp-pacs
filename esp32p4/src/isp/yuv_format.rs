#[doc = "Register `YUV_FORMAT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `YUV_FORMAT` writer"]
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
    #[doc = "Bit 0 - this bit configures the yuv mode. 0: ITU-R BT.601, 1: ITU-R BT.709"]
    #[inline(always)]
    pub fn yuv_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures the yuv range. 0: full range, 1: limit range"]
    #[inline(always)]
    pub fn yuv_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the yuv mode. 0: ITU-R BT.601, 1: ITU-R BT.709"]
    #[inline(always)]
    pub fn yuv_mode(&mut self) -> crate::BitWriter<'_, YUV_FORMAT_SPEC> {
        <crate::BitWriter<'_, YUV_FORMAT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures the yuv range. 0: full range, 1: limit range"]
    #[inline(always)]
    pub fn yuv_range(&mut self) -> crate::BitWriter<'_, YUV_FORMAT_SPEC> {
        <crate::BitWriter<'_, YUV_FORMAT_SPEC>>::new(self, 1)
    }
}
#[doc = "`YUV_FORMAT` register"]
pub struct YUV_FORMAT_SPEC;
unsafe impl crate::RegisterSpec for YUV_FORMAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

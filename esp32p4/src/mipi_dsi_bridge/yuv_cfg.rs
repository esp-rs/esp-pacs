#[doc = "Register `YUV_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `YUV_CFG` writer"]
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
    #[doc = "Bit 0 - this bit configures yuv protoocl, 0: bt.601, 1: bt.709"]
    #[inline(always)]
    pub fn protocal(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures yuv pixel endian, 0: y0u0y1v1y2u2y3v3, 1: y3u3y2v2y1u1y0v0"]
    #[inline(always)]
    pub fn yuv_pix_endian(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - this field configures yuv422 store format, 0: yuyv, 1: yvyu, 2: uyvy, 3: vyuy"]
    #[inline(always)]
    pub fn yuv422_format(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Configures yuv pixel range, 0: limit range, 1: full range"]
    #[inline(always)]
    pub fn yuv_range(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures yuv protoocl, 0: bt.601, 1: bt.709"]
    #[inline(always)]
    pub fn protocal(&mut self) -> crate::BitWriter<'_, YUV_CFG_SPEC> {
        <crate::BitWriter<'_, YUV_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures yuv pixel endian, 0: y0u0y1v1y2u2y3v3, 1: y3u3y2v2y1u1y0v0"]
    #[inline(always)]
    pub fn yuv_pix_endian(&mut self) -> crate::BitWriter<'_, YUV_CFG_SPEC> {
        <crate::BitWriter<'_, YUV_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - this field configures yuv422 store format, 0: yuyv, 1: yvyu, 2: uyvy, 3: vyuy"]
    #[inline(always)]
    pub fn yuv422_format(&mut self) -> crate::FieldWriter<'_, YUV_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, YUV_CFG_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bit 4 - Configures yuv pixel range, 0: limit range, 1: full range"]
    #[inline(always)]
    pub fn yuv_range(&mut self) -> crate::BitWriter<'_, YUV_CFG_SPEC> {
        <crate::BitWriter<'_, YUV_CFG_SPEC>>::new(self, 4)
    }
}
#[doc = "`YUV_CFG` register"]
pub struct YUV_CFG_SPEC;
unsafe impl crate::RegisterSpec for YUV_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

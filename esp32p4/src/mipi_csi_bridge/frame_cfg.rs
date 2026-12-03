#[doc = "Register `FRAME_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FRAME_CFG` writer"]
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
    #[doc = "Bits 0:11 - vadr of frame data."]
    #[inline(always)]
    pub fn vadr_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - hadr of frame data."]
    #[inline(always)]
    pub fn hadr_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bit 24 - 0: frame data doesn't contain hsync. 1: frame data contains hsync."]
    #[inline(always)]
    pub fn has_hsync_e(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 0: disable vadr check. 1: enable vadr check."]
    #[inline(always)]
    pub fn vadr_num_check(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - vadr of frame data."]
    #[inline(always)]
    pub fn vadr_num(&mut self) -> crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - hadr of frame data."]
    #[inline(always)]
    pub fn hadr_num(&mut self) -> crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, FRAME_CFG_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bit 24 - 0: frame data doesn't contain hsync. 1: frame data contains hsync."]
    #[inline(always)]
    pub fn has_hsync_e(&mut self) -> crate::BitWriter<'_, FRAME_CFG_SPEC> {
        <crate::BitWriter<'_, FRAME_CFG_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 0: disable vadr check. 1: enable vadr check."]
    #[inline(always)]
    pub fn vadr_num_check(&mut self) -> crate::BitWriter<'_, FRAME_CFG_SPEC> {
        <crate::BitWriter<'_, FRAME_CFG_SPEC>>::new(self, 25)
    }
}
#[doc = "`FRAME_CFG` register"]
pub struct FRAME_CFG_SPEC;
unsafe impl crate::RegisterSpec for FRAME_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x011e_01e0;
}

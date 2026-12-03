#[doc = "Register `GOP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GOP_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable dual stream mode. When this field is set to 1, H264_FRAME_MODE field must be set to 1 too.\\\\0: Normal mode\\\\1: Dual stream mode"]
    #[inline(always)]
    pub fn dual_stream_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Configures the frame number of one GOP.\\\\0: The frame number of one GOP is infinite\\\\Others: Actual frame number of one GOP"]
    #[inline(always)]
    pub fn gop_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable dual stream mode. When this field is set to 1, H264_FRAME_MODE field must be set to 1 too.\\\\0: Normal mode\\\\1: Dual stream mode"]
    #[inline(always)]
    pub fn dual_stream_mode(&mut self) -> crate::BitWriter<'_, GOP_CONF_SPEC> {
        <crate::BitWriter<'_, GOP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Configures the frame number of one GOP.\\\\0: The frame number of one GOP is infinite\\\\Others: Actual frame number of one GOP"]
    #[inline(always)]
    pub fn gop_num(&mut self) -> crate::FieldWriter<'_, GOP_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, GOP_CONF_SPEC, 8>>::new(self, 1)
    }
}
#[doc = "`GOP_CONF` register"]
pub struct GOP_CONF_SPEC;
unsafe impl crate::RegisterSpec for GOP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

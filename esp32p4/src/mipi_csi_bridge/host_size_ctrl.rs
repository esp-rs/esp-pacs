#[doc = "Register `HOST_SIZE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SIZE_CTRL` writer"]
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
    #[doc = "Bits 0:11 - Configures idi32 image size in y-direction, row_num - 1, valid only when yuv422_to_yuv420_en = 1"]
    #[inline(always)]
    pub fn csi_host_cm_vnum(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - Configures idi32 image size in x-direction, line_pix_num*bits_per_pix/32 - 1, valid only when yuv422_to_yuv420_en = 1"]
    #[inline(always)]
    pub fn csi_host_cm_hnum(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - Configures idi32 image size in y-direction, row_num - 1, valid only when yuv422_to_yuv420_en = 1"]
    #[inline(always)]
    pub fn csi_host_cm_vnum(&mut self) -> crate::FieldWriter<'_, HOST_SIZE_CTRL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HOST_SIZE_CTRL_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - Configures idi32 image size in x-direction, line_pix_num*bits_per_pix/32 - 1, valid only when yuv422_to_yuv420_en = 1"]
    #[inline(always)]
    pub fn csi_host_cm_hnum(&mut self) -> crate::FieldWriter<'_, HOST_SIZE_CTRL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HOST_SIZE_CTRL_SPEC, 12, u16>>::new(self, 12)
    }
}
#[doc = "`HOST_SIZE_CTRL` register"]
pub struct HOST_SIZE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HOST_SIZE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

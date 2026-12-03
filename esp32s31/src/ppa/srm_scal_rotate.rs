#[doc = "Register `SRM_SCAL_ROTATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRM_SCAL_ROTATE` writer"]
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
    #[doc = "Bits 0:7 - The integrated part of scaling coefficient in X direction."]
    #[inline(always)]
    pub fn srm_scal_x_int(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11 - The fragment part of scaling coefficient in X direction."]
    #[inline(always)]
    pub fn srm_scal_x_frag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:19 - The integrated part of scaling coefficient in Y direction."]
    #[inline(always)]
    pub fn srm_scal_y_int(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:23 - The fragment part of scaling coefficient in Y direction."]
    #[inline(always)]
    pub fn srm_scal_y_frag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:25 - The rotate angle. 0: 0 degree. 1: 90 degree. 2: 180 degree. 3: 270 degree."]
    #[inline(always)]
    pub fn srm_rotate_angle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Write 1 then write 0 to this bit to reset scaling and rotating engine."]
    #[inline(always)]
    pub fn scal_rotate_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - Image mirror in X direction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn srm_mirror_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Image mirror in Y direction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn srm_mirror_y(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - The integrated part of scaling coefficient in X direction."]
    #[inline(always)]
    pub fn srm_scal_x_int(&mut self) -> crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 8> {
        <crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:11 - The fragment part of scaling coefficient in X direction."]
    #[inline(always)]
    pub fn srm_scal_x_frag(&mut self) -> crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 4> {
        <crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:19 - The integrated part of scaling coefficient in Y direction."]
    #[inline(always)]
    pub fn srm_scal_y_int(&mut self) -> crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 8> {
        <crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:23 - The fragment part of scaling coefficient in Y direction."]
    #[inline(always)]
    pub fn srm_scal_y_frag(&mut self) -> crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 4> {
        <crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:25 - The rotate angle. 0: 0 degree. 1: 90 degree. 2: 180 degree. 3: 270 degree."]
    #[inline(always)]
    pub fn srm_rotate_angle(&mut self) -> crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 2> {
        <crate::FieldWriter<'_, SRM_SCAL_ROTATE_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - Write 1 then write 0 to this bit to reset scaling and rotating engine."]
    #[inline(always)]
    pub fn scal_rotate_rst(&mut self) -> crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC> {
        <crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Write 1 to enable scaling and rotating engine after parameter is configured."]
    #[inline(always)]
    pub fn scal_rotate_start(&mut self) -> crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC> {
        <crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Image mirror in X direction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn srm_mirror_x(&mut self) -> crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC> {
        <crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Image mirror in Y direction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn srm_mirror_y(&mut self) -> crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC> {
        <crate::BitWriter<'_, SRM_SCAL_ROTATE_SPEC>>::new(self, 29)
    }
}
#[doc = "`SRM_SCAL_ROTATE` register"]
pub struct SRM_SCAL_ROTATE_SPEC;
unsafe impl crate::RegisterSpec for SRM_SCAL_ROTATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1001;
}

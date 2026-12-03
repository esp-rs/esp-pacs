#[doc = "Register `TOUCH_ANA_PARA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_ANA_PARA` writer"]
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
    #[doc = "Bits 0:2 - need_des"]
    #[inline(always)]
    pub fn touch_touch_buf_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn touch_touch_en_cal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:10 - need_des"]
    #[inline(always)]
    pub fn touch_touch_dcap_cal(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - need_des"]
    #[inline(always)]
    pub fn touch_touch_buf_drv(&mut self) -> crate::FieldWriter<'_, TOUCH_ANA_PARA_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_ANA_PARA_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn touch_touch_en_cal(&mut self) -> crate::BitWriter<'_, TOUCH_ANA_PARA_SPEC> {
        <crate::BitWriter<'_, TOUCH_ANA_PARA_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:10 - need_des"]
    #[inline(always)]
    pub fn touch_touch_dcap_cal(&mut self) -> crate::FieldWriter<'_, TOUCH_ANA_PARA_SPEC, 7> {
        <crate::FieldWriter<'_, TOUCH_ANA_PARA_SPEC, 7>>::new(self, 4)
    }
}
#[doc = "`TOUCH_ANA_PARA` register"]
pub struct TOUCH_ANA_PARA_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_ANA_PARA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

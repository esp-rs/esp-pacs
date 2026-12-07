#[doc = "Register `SAR_TOUCH_THRES%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TOUCH_THRES%s` writer"]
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
    #[doc = "Bits 0:15 - the threshold for touch pad 1"]
    #[inline(always)]
    pub fn touch_out_th1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - the threshold for touch pad 0"]
    #[inline(always)]
    pub fn touch_out_th0(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - the threshold for touch pad 1"]
    #[inline(always)]
    pub fn touch_out_th1(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_THRES_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_THRES_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - the threshold for touch pad 0"]
    #[inline(always)]
    pub fn touch_out_th0(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_THRES_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_THRES_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SAR_TOUCH_THRES%s` register"]
pub struct SAR_TOUCH_THRES_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_THRES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

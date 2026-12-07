#[doc = "Register `MODE_YUV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE_YUV` writer"]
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
    #[doc = "Bits 0:7 - tx CH0 test mode y value"]
    #[inline(always)]
    pub fn out_test_y_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - tx CH0 test mode u value"]
    #[inline(always)]
    pub fn out_test_u_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - tx CH0 test mode v value"]
    #[inline(always)]
    pub fn out_test_v_value(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - tx CH0 test mode y value"]
    #[inline(always)]
    pub fn out_test_y_value(&mut self) -> crate::FieldWriter<'_, MODE_YUV_SPEC, 8> {
        <crate::FieldWriter<'_, MODE_YUV_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - tx CH0 test mode u value"]
    #[inline(always)]
    pub fn out_test_u_value(&mut self) -> crate::FieldWriter<'_, MODE_YUV_SPEC, 8> {
        <crate::FieldWriter<'_, MODE_YUV_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - tx CH0 test mode v value"]
    #[inline(always)]
    pub fn out_test_v_value(&mut self) -> crate::FieldWriter<'_, MODE_YUV_SPEC, 8> {
        <crate::FieldWriter<'_, MODE_YUV_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`MODE_YUV` register"]
pub struct MODE_YUV_SPEC;
unsafe impl crate::RegisterSpec for MODE_YUV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

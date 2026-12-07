#[doc = "Register `DATA_TYPE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DATA_TYPE_CFG` writer"]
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
    #[doc = "Bits 0:5 - the min value of data type used for pixel filter."]
    #[inline(always)]
    pub fn data_type_min(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13 - the max value of data type used for pixel filter."]
    #[inline(always)]
    pub fn data_type_max(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - the min value of data type used for pixel filter."]
    #[inline(always)]
    pub fn data_type_min(&mut self) -> crate::FieldWriter<'_, DATA_TYPE_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, DATA_TYPE_CFG_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 8:13 - the max value of data type used for pixel filter."]
    #[inline(always)]
    pub fn data_type_max(&mut self) -> crate::FieldWriter<'_, DATA_TYPE_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, DATA_TYPE_CFG_SPEC, 6>>::new(self, 8)
    }
}
#[doc = "`DATA_TYPE_CFG` register"]
pub struct DATA_TYPE_CFG_SPEC;
unsafe impl crate::RegisterSpec for DATA_TYPE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2f18;
}

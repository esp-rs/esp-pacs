#[doc = "Register `CALI_RESULT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CALI_RESULT` writer"]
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
    #[doc = "Bits 0:11 - cali result register for pad 0 output"]
    #[inline(always)]
    pub fn pad_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - cali result register for pad 1 output"]
    #[inline(always)]
    pub fn pad_1(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:11 - cali result register for pad 0 output"]
    #[inline(always)]
    pub fn pad_0(&mut self) -> crate::FieldWriter<'_, CALI_RESULT_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CALI_RESULT_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - cali result register for pad 1 output"]
    #[inline(always)]
    pub fn pad_1(&mut self) -> crate::FieldWriter<'_, CALI_RESULT_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CALI_RESULT_SPEC, 12, u16>>::new(self, 12)
    }
}
#[doc = "`CALI_RESULT` register"]
pub struct CALI_RESULT_SPEC;
unsafe impl crate::RegisterSpec for CALI_RESULT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

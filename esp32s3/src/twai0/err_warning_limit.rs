#[doc = "Register `ERR_WARNING_LIMIT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ERR_WARNING_LIMIT` writer"]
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
    #[doc = "Bits 0:7 - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
    #[inline(always)]
    pub fn err_warning_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
    #[inline(always)]
    pub fn err_warning_limit(&mut self) -> crate::FieldWriter<'_, ERR_WARNING_LIMIT_SPEC, 8> {
        <crate::FieldWriter<'_, ERR_WARNING_LIMIT_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`ERR_WARNING_LIMIT` register"]
pub struct ERR_WARNING_LIMIT_SPEC;
unsafe impl crate::RegisterSpec for ERR_WARNING_LIMIT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x60;
}

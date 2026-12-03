#[doc = "Register `LOG_CHECK_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_CHECK_DATA` writer"]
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
    #[doc = "Bits 0:31 - The special check data, when write this special data, it will trigger logging."]
    #[inline(always)]
    pub fn log_check_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The special check data, when write this special data, it will trigger logging."]
    #[inline(always)]
    pub fn log_check_data(&mut self) -> crate::FieldWriter<'_, LOG_CHECK_DATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LOG_CHECK_DATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LOG_CHECK_DATA` register"]
pub struct LOG_CHECK_DATA_SPEC;
unsafe impl crate::RegisterSpec for LOG_CHECK_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

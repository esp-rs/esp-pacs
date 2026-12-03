#[doc = "Register `TX_SECURITY_ERROR_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_SECURITY_ERROR_CNT` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn tx_security_error_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn tx_security_error_cnt(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_SECURITY_ERROR_CNT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TX_SECURITY_ERROR_CNT_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`TX_SECURITY_ERROR_CNT` register"]
pub struct TX_SECURITY_ERROR_CNT_SPEC;
unsafe impl crate::RegisterSpec for TX_SECURITY_ERROR_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

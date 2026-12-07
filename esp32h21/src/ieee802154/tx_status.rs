#[doc = "Register `TX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_STATUS` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tx_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn tx_abort_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn tx_sec_error_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tx_state(&mut self) -> crate::FieldWriter<'_, TX_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, TX_STATUS_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn tx_abort_status(&mut self) -> crate::FieldWriter<'_, TX_STATUS_SPEC, 5> {
        <crate::FieldWriter<'_, TX_STATUS_SPEC, 5>>::new(self, 4)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn tx_sec_error_code(&mut self) -> crate::FieldWriter<'_, TX_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, TX_STATUS_SPEC, 4>>::new(self, 16)
    }
}
#[doc = "`TX_STATUS` register"]
pub struct TX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

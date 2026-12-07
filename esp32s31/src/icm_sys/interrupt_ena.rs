#[doc = "Register `INTERRUPT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERRUPT_ENA` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_dec_failure_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_timeout_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_dec_failure_int_ena(&mut self) -> crate::BitWriter<'_, INTERRUPT_ENA_SPEC> {
        <crate::BitWriter<'_, INTERRUPT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_timeout_int_ena(&mut self) -> crate::BitWriter<'_, INTERRUPT_ENA_SPEC> {
        <crate::BitWriter<'_, INTERRUPT_ENA_SPEC>>::new(self, 1)
    }
}
#[doc = "`INTERRUPT_ENA` register"]
pub struct INTERRUPT_ENA_SPEC;
unsafe impl crate::RegisterSpec for INTERRUPT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

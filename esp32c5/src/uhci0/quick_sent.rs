#[doc = "Register `QUICK_SENT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `QUICK_SENT` writer"]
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
    #[doc = "Bits 0:2 - Configures the source of data to be transmitted in single_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn single_send_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Configures the source of data to be transmitted in always_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn always_send_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Configures whether or not to enable always_send mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn always_send_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the source of data to be transmitted in single_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn single_send_num(&mut self) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - Write 1 to enable single_send mode."]
    #[inline(always)]
    pub fn single_send_en(&mut self) -> crate::BitWriter<'_, QUICK_SENT_SPEC> {
        <crate::BitWriter<'_, QUICK_SENT_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - Configures the source of data to be transmitted in always_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn always_send_num(&mut self) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7 - Configures whether or not to enable always_send mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn always_send_en(&mut self) -> crate::BitWriter<'_, QUICK_SENT_SPEC> {
        <crate::BitWriter<'_, QUICK_SENT_SPEC>>::new(self, 7)
    }
}
#[doc = "`QUICK_SENT` register"]
pub struct QUICK_SENT_SPEC;
unsafe impl crate::RegisterSpec for QUICK_SENT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

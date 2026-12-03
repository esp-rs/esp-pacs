#[doc = "Register `INTR_SIG_IDX_ASSERT_IN_SEC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTR_SIG_IDX_ASSERT_IN_SEC` writer"]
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
    #[doc = "Bits 0:5 - NA"]
    #[inline(always)]
    pub fn core1_intr_sig_idx_assert_in_sec(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - NA"]
    #[inline(always)]
    pub fn core1_intr_sig_idx_assert_in_sec(
        &mut self,
    ) -> crate::FieldWriter<'_, INTR_SIG_IDX_ASSERT_IN_SEC_SPEC, 6> {
        <crate::FieldWriter<'_, INTR_SIG_IDX_ASSERT_IN_SEC_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`INTR_SIG_IDX_ASSERT_IN_SEC` register"]
pub struct INTR_SIG_IDX_ASSERT_IN_SEC_SPEC;
unsafe impl crate::RegisterSpec for INTR_SIG_IDX_ASSERT_IN_SEC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

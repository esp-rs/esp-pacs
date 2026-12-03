#[doc = "Register `SIG_IDX_ASSERT_IN_SEC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SIG_IDX_ASSERT_IN_SEC` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn int_sig_idx_assert_in_s(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn int_sig_idx_assert_in_m(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn int_sig_idx_assert_in_s(
        &mut self,
    ) -> crate::FieldWriter<'_, SIG_IDX_ASSERT_IN_SEC_SPEC, 6> {
        <crate::FieldWriter<'_, SIG_IDX_ASSERT_IN_SEC_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn int_sig_idx_assert_in_m(
        &mut self,
    ) -> crate::FieldWriter<'_, SIG_IDX_ASSERT_IN_SEC_SPEC, 6> {
        <crate::FieldWriter<'_, SIG_IDX_ASSERT_IN_SEC_SPEC, 6>>::new(self, 6)
    }
}
#[doc = "`SIG_IDX_ASSERT_IN_SEC` register"]
pub struct SIG_IDX_ASSERT_IN_SEC_SPEC;
unsafe impl crate::RegisterSpec for SIG_IDX_ASSERT_IN_SEC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Represents the working status of the AES accelerator. \\\\ In Typical AES working mode:\\\\ 0: IDLE\\\\ 1: WORK\\\\ 2: No effect\\\\ 3: No effect\\\\ In DMA-AES working mode:\\\\ 0: IDLE\\\\ 1: WORK\\\\ 2: DONE\\\\ 3: No effect\\\\"]
    #[inline(always)]
    pub fn state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
#[doc = "`STATE` register"]
pub struct STATE_SPEC;
unsafe impl crate::RegisterSpec for STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

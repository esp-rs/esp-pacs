#[doc = "Register `MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE` writer"]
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
    #[doc = "Bits 0:3 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA2-224\\\\ 2: SHA2-256\\\\ 3: SHA2-384\\\\ 4: SHA2-512\\\\ 5: SHA2-512/224\\\\ 6: SHA2-512/256\\\\ 7: SHA2-512/t\\\\ 8: SHA3-224\\\\ 9: SHA3-256\\\\ 10: SHA3-384\\\\ 11: SHA3-512\\\\ 12: SHAKE128\\\\ 13: SHAKE256\\\\ 14: SM3\\\\"]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA2-224\\\\ 2: SHA2-256\\\\ 3: SHA2-384\\\\ 4: SHA2-512\\\\ 5: SHA2-512/224\\\\ 6: SHA2-512/256\\\\ 7: SHA2-512/t\\\\ 8: SHA3-224\\\\ 9: SHA3-256\\\\ 10: SHA3-384\\\\ 11: SHA3-512\\\\ 12: SHAKE128\\\\ 13: SHAKE256\\\\ 14: SM3\\\\"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, MODE_SPEC, 4> {
        <crate::FieldWriter<'_, MODE_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`MODE` register"]
pub struct MODE_SPEC;
unsafe impl crate::RegisterSpec for MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}

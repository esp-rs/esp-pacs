#[doc = "Register `CRYPTO_KEY_SLOT_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CRYPTO_KEY_SLOT_STATE` writer"]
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
    #[doc = "Enable the key slot corresponding to this bit"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `KEY_SLOT_ENABLE0` field.</div>"]
    #[inline(always)]
    pub fn key_slot_enable(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 25][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Enable the key slot corresponding to this bit"]
    #[inline(always)]
    pub fn key_slot_enable_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 25)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Enable the key slot corresponding to this bit"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `KEY_SLOT_ENABLE0` field.</div>"]
    #[inline(always)]
    pub fn key_slot_enable(&mut self, n: u8) -> crate::BitWriter<'_, CRYPTO_KEY_SLOT_STATE_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 25][n as usize];
        <crate::BitWriter<'_, CRYPTO_KEY_SLOT_STATE_SPEC>>::new(self, n)
    }
}
#[doc = "`CRYPTO_KEY_SLOT_STATE` register"]
pub struct CRYPTO_KEY_SLOT_STATE_SPEC;
unsafe impl crate::RegisterSpec for CRYPTO_KEY_SLOT_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

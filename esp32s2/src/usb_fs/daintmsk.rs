#[doc = "Register `DAINTMSK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DAINTMSK` writer"]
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
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `INEPMSK0` field.</div>"]
    #[inline(always)]
    pub fn inepmsk(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn inepmsk_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 7)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OUTEPMSK0` field.</div>"]
    #[inline(always)]
    pub fn outepmsk(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn outepmsk_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 7)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `INEPMSK0` field.</div>"]
    #[inline(always)]
    pub fn inepmsk(&mut self, n: u8) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, n)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OUTEPMSK0` field.</div>"]
    #[inline(always)]
    pub fn outepmsk(&mut self, n: u8) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, n + 16)
    }
}
#[doc = "`DAINTMSK` register"]
pub struct DAINTMSK_SPEC;
unsafe impl crate::RegisterSpec for DAINTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

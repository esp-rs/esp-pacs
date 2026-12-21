#[doc = "Register `TX_ERROR_CLEAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_ERROR_CLEAR` writer"]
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
    #[doc = "Collision clear bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_COLLISION0` field.</div>"]
    #[inline(always)]
    pub fn slot_collision(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Collision clear bit for slot index j"]
    #[inline(always)]
    pub fn slot_collision_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 5)
    }
    #[doc = "Timeout clear bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_TIMEOUT0` field.</div>"]
    #[inline(always)]
    pub fn slot_timeout(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Timeout clear bit for slot index j"]
    #[inline(always)]
    pub fn slot_timeout_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 5)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Collision clear bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_COLLISION0` field.</div>"]
    #[inline(always)]
    pub fn slot_collision(&mut self, n: u8) -> crate::BitWriter<'_, TX_ERROR_CLEAR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitWriter<'_, TX_ERROR_CLEAR_SPEC>>::new(self, n)
    }
    #[doc = "Timeout clear bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_TIMEOUT0` field.</div>"]
    #[inline(always)]
    pub fn slot_timeout(&mut self, n: u8) -> crate::BitWriter<'_, TX_ERROR_CLEAR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitWriter<'_, TX_ERROR_CLEAR_SPEC>>::new(self, n + 16)
    }
}
#[doc = "`TX_ERROR_CLEAR` register"]
pub struct TX_ERROR_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for TX_ERROR_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

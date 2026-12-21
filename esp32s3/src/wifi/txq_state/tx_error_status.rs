#[doc = "Register `TX_ERROR_STATUS` reader"]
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
    #[doc = "Collision status bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_COLLISION0` field.</div>"]
    #[inline(always)]
    pub fn slot_collision(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Collision status bit for slot index j"]
    #[inline(always)]
    pub fn slot_collision_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 5)
    }
    #[doc = "Timeout status bit for slot index j"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SLOT_TIMEOUT0` field.</div>"]
    #[inline(always)]
    pub fn slot_timeout(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 5][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Timeout status bit for slot index j"]
    #[inline(always)]
    pub fn slot_timeout_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 5)
    }
}
#[doc = "`TX_ERROR_STATUS` register"]
pub struct TX_ERROR_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TX_ERROR_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

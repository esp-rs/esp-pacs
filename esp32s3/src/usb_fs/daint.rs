#[doc = "Register `DAINT` reader"]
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
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `INEPINT0` field.</div>"]
    #[inline(always)]
    pub fn inepint(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn inepint_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 7)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OUTEPINT0` field.</div>"]
    #[inline(always)]
    pub fn outepint(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 7][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn outepint_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 7)
    }
}
#[doc = "`DAINT` register"]
pub struct DAINT_SPEC;
unsafe impl crate::RegisterSpec for DAINT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

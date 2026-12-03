#[doc = "Register `CH_ENA_AD1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH_ENA_AD1` writer"]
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
    #[doc = "Represents ch(32-49) enable status.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH_ENA32` field.</div>"]
    #[inline(always)]
    pub fn ch_ena(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 18][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Represents ch(32-49) enable status.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn ch_ena_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 18)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Represents ch(32-49) enable status.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH_ENA32` field.</div>"]
    #[inline(always)]
    pub fn ch_ena(&mut self, n: u8) -> crate::BitWriter<'_, CH_ENA_AD1_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 18][n as usize];
        <crate::BitWriter<'_, CH_ENA_AD1_SPEC>>::new(self, n)
    }
}
#[doc = "`CH_ENA_AD1` register"]
pub struct CH_ENA_AD1_SPEC;
unsafe impl crate::RegisterSpec for CH_ENA_AD1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

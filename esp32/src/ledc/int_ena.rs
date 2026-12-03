#[doc = "Register `INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_ENA` writer"]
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
    #[doc = "The interrupt enable bit for high speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `HSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn hstimer_ovf(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for high speed channel(0-3) counter overflow interrupt."]
    #[inline(always)]
    pub fn hstimer_ovf_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 4)
    }
    #[doc = "The interrupt enable bit for low speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `LSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn lstimer_ovf(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for low speed channel(0-3) counter overflow interrupt."]
    #[inline(always)]
    pub fn lstimer_ovf_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 4, 1, 1, 4)
    }
    #[doc = "The interrupt enable bit for high speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_HSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_hsch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 8)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for high speed channel (0-7) duty change done interrupt."]
    #[inline(always)]
    pub fn duty_chng_end_hsch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 8, 1, 1, 8)
    }
    #[doc = "The interrupt enable bit for low speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_LSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_lsch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for low speed channel (0-7) duty change done interrupt."]
    #[inline(always)]
    pub fn duty_chng_end_lsch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The interrupt enable bit for high speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `HSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn hstimer_ovf(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n)
    }
    #[doc = "The interrupt enable bit for low speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `LSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn lstimer_ovf(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n + 4)
    }
    #[doc = "The interrupt enable bit for high speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_HSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_hsch(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n + 8)
    }
    #[doc = "The interrupt enable bit for low speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_LSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_lsch(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n + 16)
    }
}
#[doc = "`INT_ENA` register"]
pub struct INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

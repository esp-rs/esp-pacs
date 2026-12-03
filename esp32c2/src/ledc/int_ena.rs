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
    #[doc = "The interrupt enable bit for the TIMER(0-3)_OVF interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn timer_ovf(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for the TIMER(0-3)_OVF interrupt."]
    #[inline(always)]
    pub fn timer_ovf_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 4)
    }
    #[doc = "The interrupt enable bit for the DUTY_CHNG_END_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_CH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_ch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for the DUTY_CHNG_END_CH(0-5) interrupt."]
    #[inline(always)]
    pub fn duty_chng_end_ch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 4, 1, 1, 6)
    }
    #[doc = "The interrupt enable bit for the OVF_CNT_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OVF_CNT_CH0` field.</div>"]
    #[inline(always)]
    pub fn ovf_cnt_ch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 10)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt enable bit for the OVF_CNT_CH(0-5) interrupt."]
    #[inline(always)]
    pub fn ovf_cnt_ch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 10, 1, 1, 6)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The interrupt enable bit for the TIMER(0-3)_OVF interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn timer_ovf(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n)
    }
    #[doc = "The interrupt enable bit for the DUTY_CHNG_END_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_CH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_ch(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n + 4)
    }
    #[doc = "The interrupt enable bit for the OVF_CNT_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OVF_CNT_CH0` field.</div>"]
    #[inline(always)]
    pub fn ovf_cnt_ch(&mut self, n: u8) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, n + 10)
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

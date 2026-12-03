#[doc = "Register `INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_RAW` writer"]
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
    #[doc = "Triggered when the timer(0-3) has reached its maximum counter value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn timer_ovf(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Triggered when the timer(0-3) has reached its maximum counter value."]
    #[inline(always)]
    pub fn timer_ovf_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 4)
    }
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the gradual change of duty has finished."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_CH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_ch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the gradual change of duty has finished."]
    #[inline(always)]
    pub fn duty_chng_end_ch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 4, 1, 1, 8)
    }
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the OVF_CNT has reached the value specified by LEDC.CHx.CONF0.OVF_NUM."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OVF_CNT_CH0` field.</div>"]
    #[inline(always)]
    pub fn ovf_cnt_ch(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 12)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the OVF_CNT has reached the value specified by LEDC.CHx.CONF0.OVF_NUM."]
    #[inline(always)]
    pub fn ovf_cnt_ch_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 12, 1, 1, 8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Triggered when the timer(0-3) has reached its maximum counter value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn timer_ovf(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n)
    }
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the gradual change of duty has finished."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_CH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_ch(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 4)
    }
    #[doc = "Interrupt raw bit for channel (0-7). Triggered when the OVF_CNT has reached the value specified by LEDC.CHx.CONF0.OVF_NUM."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OVF_CNT_CH0` field.</div>"]
    #[inline(always)]
    pub fn ovf_cnt_ch(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 12)
    }
}
#[doc = "`INT_RAW` register"]
pub struct INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

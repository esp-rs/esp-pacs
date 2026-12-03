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
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmission done."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmission done."]
    #[inline(always)]
    pub fn ch_tx_end_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 2)
    }
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when reception done."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 2)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when reception done."]
    #[inline(always)]
    pub fn ch_rx_end_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 2, 1, 1, 2)
    }
    #[doc = "todo"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "todo"]
    #[inline(always)]
    pub fn ch_tx_err_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 4, 1, 1, 2)
    }
    #[doc = "todo"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 6)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "todo"]
    #[inline(always)]
    pub fn ch_rx_err_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 6, 1, 1, 2)
    }
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmitter sent more data than configured value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 8)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmitter sent more data than configured value."]
    #[inline(always)]
    pub fn ch_tx_thr_event_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 8, 1, 1, 2)
    }
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when receiver receive more data than configured value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 10)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when receiver receive more data than configured value."]
    #[inline(always)]
    pub fn ch_rx_thr_event_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 10, 1, 1, 2)
    }
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when the loop count reaches the configured threshold value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 12)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when the loop count reaches the configured threshold value."]
    #[inline(always)]
    pub fn ch_tx_loop_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 12, 1, 1, 2)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmission done."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n)
    }
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when reception done."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 2)
    }
    #[doc = "todo"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 4)
    }
    #[doc = "todo"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 6)
    }
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when transmitter sent more data than configured value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 8)
    }
    #[doc = "The interrupt raw bit for CHANNEL(2-3). Triggered when receiver receive more data than configured value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, n + 10)
    }
    #[doc = "The interrupt raw bit for CHANNEL(0-1). Triggered when the loop count reaches the configured threshold value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&mut self, n: u8) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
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

#[doc = "Register `INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Set this bit to clear theCH(0-3)_TX_END_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n)
    }
    #[doc = "Set this bit to clear theCH(0-3)_ERR_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 4)
    }
    #[doc = "Set this bit to clear theCH(0-3)_TX_THR_EVENT_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 8)
    }
    #[doc = "Set this bit to clear theCH(0-3)_TX_LOOP_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 12)
    }
    #[doc = "Set this bit to clear theCH(4-7)_RX_END_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH4_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 16)
    }
    #[doc = "Set this bit to clear theCH(4-7)_ERR_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH4_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 20)
    }
    #[doc = "Set this bit to clear theCH(4-7)_RX_THR_EVENT_INT interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH4_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 24)
    }
    #[doc = "Bit 28 - Set this bit to clear the CH3_DMA_ACCESS_FAIL_INT interrupt."]
    #[inline(always)]
    pub fn ch3_dma_access_fail(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to clear the CH7_DMA_ACCESS_FAIL_INT interrupt."]
    #[inline(always)]
    pub fn ch7_dma_access_fail(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 29)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x3fff_ffff;
}

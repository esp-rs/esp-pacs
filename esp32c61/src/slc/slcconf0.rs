#[doc = "Register `SLCCONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLCCONF0` writer"]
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
    #[doc = "Bit 0 - Configures whether to reset TX (host to slave) FSM (finite state machine) in SLC0."]
    #[inline(always)]
    pub fn sdio_slc0_tx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to reset RX (slave to host) FSM in SCL0."]
    #[inline(always)]
    pub fn sdio_slc0_rx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether SCL0 loops around when the slave buffer finishes receiving packets from the host."]
    #[inline(always)]
    pub fn sdio_slc0_tx_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether SCL0 loops around when the slave buffer finishes sending packets to the host."]
    #[inline(always)]
    pub fn sdio_slc0_rx_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether SCL0 changes the owner bit of RX linked list."]
    #[inline(always)]
    pub fn sdio_slc0_rx_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Please initialize to 1, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_rx_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether SCL0 can use AHB burst operation when reading the RX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc0_rxdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether SCL0 can use AHB burst operation when read data from memory."]
    #[inline(always)]
    pub fn sdio_slc0_rxdata_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether SCL0 can use AHB burst operation when read the TX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc0_txdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether SCL0 can use AHB burst operation when send data to memory."]
    #[inline(always)]
    pub fn sdio_slc0_txdata_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_token_auto_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether to reset TX FSM in SLC1."]
    #[inline(always)]
    pub fn sdio_slc1_tx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether to reset RX FSM in SLC1."]
    #[inline(always)]
    pub fn sdio_slc1_rx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures whether SCL1 loops around when the slave buffer finishes receiving packets from the host."]
    #[inline(always)]
    pub fn sdio_slc1_tx_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether SCL1 loops around when the slave buffer finishes sending packets to the host."]
    #[inline(always)]
    pub fn sdio_slc1_rx_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configures whether SCL1 changes the owner bit of the RX linked list."]
    #[inline(always)]
    pub fn sdio_slc1_rx_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Please initialize to 1, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_rx_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Configures whether SCL1 can use AHB burst operation when read the RX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc1_rxdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Configures whether SCL1 can use AHB burst operation when reading data from memory."]
    #[inline(always)]
    pub fn sdio_slc1_rxdata_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether SCL1 can use AHB burst operation when read the TX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc1_txdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether SCL1 can use AHB burst operation when send data to memory."]
    #[inline(always)]
    pub fn sdio_slc1_txdata_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_token_auto_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to reset TX (host to slave) FSM (finite state machine) in SLC0."]
    #[inline(always)]
    pub fn sdio_slc0_tx_rst(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to reset RX (slave to host) FSM in SCL0."]
    #[inline(always)]
    pub fn sdio_slc0_rx_rst(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - Configures whether SCL0 loops around when the slave buffer finishes receiving packets from the host."]
    #[inline(always)]
    pub fn sdio_slc0_tx_loop_test(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether SCL0 loops around when the slave buffer finishes sending packets to the host."]
    #[inline(always)]
    pub fn sdio_slc0_rx_loop_test(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether SCL0 changes the owner bit of RX linked list."]
    #[inline(always)]
    pub fn sdio_slc0_rx_auto_wrback(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Please initialize to 1, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_rx_no_restart_clr(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether SCL0 can use AHB burst operation when reading the RX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc0_rxdscr_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether SCL0 can use AHB burst operation when read data from memory."]
    #[inline(always)]
    pub fn sdio_slc0_rxdata_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - Configures whether SCL0 can use AHB burst operation when read the TX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc0_txdscr_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether SCL0 can use AHB burst operation when send data to memory."]
    #[inline(always)]
    pub fn sdio_slc0_txdata_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_token_auto_clr(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - Configures whether to reset TX FSM in SLC1."]
    #[inline(always)]
    pub fn sdio_slc1_tx_rst(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether to reset RX FSM in SLC1."]
    #[inline(always)]
    pub fn sdio_slc1_rx_rst(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 20 - Configures whether SCL1 loops around when the slave buffer finishes receiving packets from the host."]
    #[inline(always)]
    pub fn sdio_slc1_tx_loop_test(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether SCL1 loops around when the slave buffer finishes sending packets to the host."]
    #[inline(always)]
    pub fn sdio_slc1_rx_loop_test(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether SCL1 changes the owner bit of the RX linked list."]
    #[inline(always)]
    pub fn sdio_slc1_rx_auto_wrback(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Please initialize to 1, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_rx_no_restart_clr(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether SCL1 can use AHB burst operation when read the RX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc1_rxdscr_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether SCL1 can use AHB burst operation when reading data from memory."]
    #[inline(always)]
    pub fn sdio_slc1_rxdata_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 28 - Configures whether SCL1 can use AHB burst operation when read the TX linked list from memory."]
    #[inline(always)]
    pub fn sdio_slc1_txdscr_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether SCL1 can use AHB burst operation when send data to memory."]
    #[inline(always)]
    pub fn sdio_slc1_txdata_burst_en(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_token_auto_clr(&mut self) -> crate::BitWriter<'_, SLCCONF0_SPEC> {
        <crate::BitWriter<'_, SLCCONF0_SPEC>>::new(self, 30)
    }
}
#[doc = "`SLCCONF0` register"]
pub struct SLCCONF0_SPEC;
unsafe impl crate::RegisterSpec for SLCCONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff3c_ff00;
}

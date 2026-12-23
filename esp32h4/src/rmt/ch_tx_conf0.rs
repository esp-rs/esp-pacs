#[doc = "Register `CH%s_TX_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_TX_CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the position of carrier wave for channel %s. \\\\ 0: Add carrier wave on low level\\\\ 1: Add carrier wave on high level\\\\\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CARRIER_OUT_LV {
    #[doc = "0: Add or demodulate carrier wave on low level."]
    Low  = 0,
    #[doc = "1: Add or demodulate carrier wave on high level."]
    High = 1,
}
impl From<CARRIER_OUT_LV> for bool {
    #[inline(always)]
    fn from(variant: CARRIER_OUT_LV) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CARRIER_OUT_LV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CARRIER_OUT_LV {
        match self.bits {
            false => CARRIER_OUT_LV::Low,
            true => CARRIER_OUT_LV::High,
        }
    }
    #[doc = "Add or demodulate carrier wave on low level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == CARRIER_OUT_LV::Low
    }
    #[doc = "Add or demodulate carrier wave on high level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == CARRIER_OUT_LV::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CARRIER_OUT_LV>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Add or demodulate carrier wave on low level."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(CARRIER_OUT_LV::Low)
    }
    #[doc = "Add or demodulate carrier wave on high level."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(CARRIER_OUT_LV::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 3 - Configures whether to enable continuous TX mode for channel %s. \\\\ 0: No Effect\\\\ 1: Enable\\\\ In this mode, the transmitter starts transmission from the first data. If an end-marker is encountered, the transmitter starts transmitting data from the first data again. if no end-marker is encountered, the transmitter starts transmitting the first data again when the last data is transmitted.\\\\"]
    #[inline(always)]
    pub fn tx_conti_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable wrap TX mode for channel %s. \\\\ 0: No effect\\\\ 1: Enable\\\\ In this mode, if the TX data size is larger than the channel's RAM block size, the transmitter continues transmitting the first data to the last data in loops.\\\\"]
    #[inline(always)]
    pub fn mem_tx_wrap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures the level of output signal for channel %s when the transmitter is in idle state."]
    #[inline(always)]
    pub fn idle_out_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether to enable the output for channel %s in idle state. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn idle_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether to stop the transmitter of channel %s sending data out. \\\\ 0: No effect\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn tx_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - Configures the divider for clock of channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn div_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18 - Configures the maximum number of memory blocks allocated to channel %s."]
    #[inline(always)]
    pub fn mem_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 20 - Configures whether to add carrier modulation on the output signal only at data-sending state for channel %s. \\\\ 0: Add carrier modulation on the output signal at data-sending state and idle state for channel %s\\\\ 1: Add carrier modulation on the output signal only at data-sending state for channel %s\\\\ Only valid when RMT_CARRIER_EN_CH%s is 1.\\\\"]
    #[inline(always)]
    pub fn carrier_eff_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether to enable the carrier modulation on output signal for channel %s. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn carrier_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configures the position of carrier wave for channel %s. \\\\ 0: Add carrier wave on low level\\\\ 1: Add carrier wave on high level\\\\"]
    #[inline(always)]
    pub fn carrier_out_lv(&self) -> crate::BitReader<CARRIER_OUT_LV> {
        <crate::BitReader<CARRIER_OUT_LV>>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable sending data in channel %s. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to reset RAM read address accessed by the transmitter for channel %s. \\\\ 0: No effect\\\\ 1: Reset\\\\"]
    #[inline(always)]
    pub fn mem_rd_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to reset RAM W/R address accessed by APB FIFO for channel %s. \\\\ 0: No effect\\\\ 1: Reset\\\\"]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether to enable continuous TX mode for channel %s. \\\\ 0: No Effect\\\\ 1: Enable\\\\ In this mode, the transmitter starts transmission from the first data. If an end-marker is encountered, the transmitter starts transmitting data from the first data again. if no end-marker is encountered, the transmitter starts transmitting the first data again when the last data is transmitted.\\\\"]
    #[inline(always)]
    pub fn tx_conti_mode(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to enable wrap TX mode for channel %s. \\\\ 0: No effect\\\\ 1: Enable\\\\ In this mode, if the TX data size is larger than the channel's RAM block size, the transmitter continues transmitting the first data to the last data in loops.\\\\"]
    #[inline(always)]
    pub fn mem_tx_wrap_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures the level of output signal for channel %s when the transmitter is in idle state."]
    #[inline(always)]
    pub fn idle_out_lv(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether to enable the output for channel %s in idle state. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn idle_out_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether to stop the transmitter of channel %s sending data out. \\\\ 0: No effect\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn tx_stop(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - Configures the divider for clock of channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn div_cnt(&mut self) -> crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:18 - Configures the maximum number of memory blocks allocated to channel %s."]
    #[inline(always)]
    pub fn mem_size(&mut self) -> crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 20 - Configures whether to add carrier modulation on the output signal only at data-sending state for channel %s. \\\\ 0: Add carrier modulation on the output signal at data-sending state and idle state for channel %s\\\\ 1: Add carrier modulation on the output signal only at data-sending state for channel %s\\\\ Only valid when RMT_CARRIER_EN_CH%s is 1.\\\\"]
    #[inline(always)]
    pub fn carrier_eff_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether to enable the carrier modulation on output signal for channel %s. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn carrier_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures the position of carrier wave for channel %s. \\\\ 0: Add carrier wave on low level\\\\ 1: Add carrier wave on high level\\\\"]
    #[inline(always)]
    pub fn carrier_out_lv(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC, CARRIER_OUT_LV> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC, CARRIER_OUT_LV>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn afifo_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Synchronization bit for channel %s."]
    #[inline(always)]
    pub fn conf_update(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 24)
    }
}
#[doc = "`CH%s_TX_CONF0` register"]
pub struct CH_TX_CONF0_SPEC;
unsafe impl crate::RegisterSpec for CH_TX_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0071_0200;
}

#[doc = "Register `TIMING` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMING` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Number of delay cycles for BCK signal into the transmitter based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN_DELAY {
    #[doc = "0: Delayed by 1.5 I2S0_CLK cycles."]
    Cycles1_5 = 0,
    #[doc = "1: Delayed by 2.5 I2S0_CLK cycles."]
    Cycles2_5 = 1,
    #[doc = "2: Delayed by 3.5 I2S0_CLK cycles."]
    Cycles3_5 = 2,
    #[doc = "3: Delayed by 4.5 I2S0_CLK cycles."]
    Cycles4_5 = 3,
}
impl From<IN_DELAY> for u8 {
    #[inline(always)]
    fn from(variant: IN_DELAY) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN_DELAY {
    type Ux = u8;
}
impl crate::IsEnum for IN_DELAY {}
impl crate::FieldReader<IN_DELAY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IN_DELAY {
        match self.bits {
            0 => IN_DELAY::Cycles1_5,
            1 => IN_DELAY::Cycles2_5,
            2 => IN_DELAY::Cycles3_5,
            3 => IN_DELAY::Cycles4_5,
            _ => unreachable!(),
        }
    }
    #[doc = "Delayed by 1.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles1_5(&self) -> bool {
        *self == IN_DELAY::Cycles1_5
    }
    #[doc = "Delayed by 2.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles2_5(&self) -> bool {
        *self == IN_DELAY::Cycles2_5
    }
    #[doc = "Delayed by 3.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles3_5(&self) -> bool {
        *self == IN_DELAY::Cycles3_5
    }
    #[doc = "Delayed by 4.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles4_5(&self) -> bool {
        *self == IN_DELAY::Cycles4_5
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, IN_DELAY, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Delayed by 1.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles1_5(self) -> &'a mut REG::W {
        self.variant(IN_DELAY::Cycles1_5)
    }
    #[doc = "Delayed by 2.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles2_5(self) -> &'a mut REG::W {
        self.variant(IN_DELAY::Cycles2_5)
    }
    #[doc = "Delayed by 3.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles3_5(self) -> &'a mut REG::W {
        self.variant(IN_DELAY::Cycles3_5)
    }
    #[doc = "Delayed by 4.5 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles4_5(self) -> &'a mut REG::W {
        self.variant(IN_DELAY::Cycles4_5)
    }
}
#[doc = "Number of delay cycles for BCK signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_DELAY {
    #[doc = "0: Delayed by 0 I2S0_CLK cycles."]
    Cycles0 = 0,
    #[doc = "1: Delayed by 1 I2S0_CLK cycle."]
    Cycles1 = 1,
    #[doc = "2: Delayed by 2 I2S0_CLK cycles."]
    Cycles2 = 2,
    #[doc = "3: Delayed by 3 I2S0_CLK cycles."]
    Cycles3 = 3,
}
impl From<OUT_DELAY> for u8 {
    #[inline(always)]
    fn from(variant: OUT_DELAY) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_DELAY {
    type Ux = u8;
}
impl crate::IsEnum for OUT_DELAY {}
impl crate::FieldReader<OUT_DELAY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_DELAY {
        match self.bits {
            0 => OUT_DELAY::Cycles0,
            1 => OUT_DELAY::Cycles1,
            2 => OUT_DELAY::Cycles2,
            3 => OUT_DELAY::Cycles3,
            _ => unreachable!(),
        }
    }
    #[doc = "Delayed by 0 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles0(&self) -> bool {
        *self == OUT_DELAY::Cycles0
    }
    #[doc = "Delayed by 1 I2S0_CLK cycle."]
    #[inline(always)]
    pub fn is_cycles1(&self) -> bool {
        *self == OUT_DELAY::Cycles1
    }
    #[doc = "Delayed by 2 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles2(&self) -> bool {
        *self == OUT_DELAY::Cycles2
    }
    #[doc = "Delayed by 3 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn is_cycles3(&self) -> bool {
        *self == OUT_DELAY::Cycles3
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, OUT_DELAY, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Delayed by 0 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles0(self) -> &'a mut REG::W {
        self.variant(OUT_DELAY::Cycles0)
    }
    #[doc = "Delayed by 1 I2S0_CLK cycle."]
    #[inline(always)]
    pub fn cycles1(self) -> &'a mut REG::W {
        self.variant(OUT_DELAY::Cycles1)
    }
    #[doc = "Delayed by 2 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles2(self) -> &'a mut REG::W {
        self.variant(OUT_DELAY::Cycles2)
    }
    #[doc = "Delayed by 3 I2S0_CLK cycles."]
    #[inline(always)]
    pub fn cycles3(self) -> &'a mut REG::W {
        self.variant(OUT_DELAY::Cycles3)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Number of delay cycles for BCK signal into the transmitter based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn tx_bck_in_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Number of delay cycles for WS signal into the transmitter based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn tx_ws_in_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Number of delay cycles for BCK signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_bck_in_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Number of delay cycles for WS signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_ws_in_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Number of delay cycles for SD signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_sd_in_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Number of delay cycles for BCK signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_bck_out_delay(&self) -> crate::FieldReader<OUT_DELAY> {
        <crate::FieldReader<OUT_DELAY>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Number of delay cycles for WS signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_ws_out_delay(&self) -> crate::FieldReader<OUT_DELAY> {
        <crate::FieldReader<OUT_DELAY>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Number of delay cycles for SD signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_sd_out_delay(&self) -> crate::FieldReader<OUT_DELAY> {
        <crate::FieldReader<OUT_DELAY>>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Number of delay cycles for WS signal out of the receiver based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn rx_ws_out_delay(&self) -> crate::FieldReader<OUT_DELAY> {
        <crate::FieldReader<OUT_DELAY>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Number of delay cycles for BCK signal out of the receiver based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn rx_bck_out_delay(&self) -> crate::FieldReader<OUT_DELAY> {
        <crate::FieldReader<OUT_DELAY>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20 - Set this bit to synchronize signals into the transmitter by two flip-flop synchronizer. 0: the signals will be firstly clocked by rising clock edge , then clocked by falling clock edge. 1: the signals will be firstly clocked by falling clock edge, then clocked by rising clock edge."]
    #[inline(always)]
    pub fn tx_dsync_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to synchronize signals into the receiver by two flip-flop synchronizer. 0: the signals will be clocked by rising clock edge firstly, then clocked by falling clock edge. 1: the signals will be clocked by falling clock edge firstly, then clocked by rising clock edge."]
    #[inline(always)]
    pub fn rx_dsync_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - Number of delay cycles for data valid flag based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn data_enable_delay(&self) -> crate::FieldReader<IN_DELAY> {
        <crate::FieldReader<IN_DELAY>>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Set this bit to invert BCK signal input to the slave transmitter."]
    #[inline(always)]
    pub fn tx_bck_in_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Number of delay cycles for BCK signal into the transmitter based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn tx_bck_in_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Number of delay cycles for WS signal into the transmitter based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn tx_ws_in_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Number of delay cycles for BCK signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_bck_in_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Number of delay cycles for WS signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_ws_in_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Number of delay cycles for SD signal into the receiver based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn rx_sd_in_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Number of delay cycles for BCK signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_bck_out_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Number of delay cycles for WS signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_ws_out_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Number of delay cycles for SD signal out of the transmitter based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn tx_sd_out_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Number of delay cycles for WS signal out of the receiver based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn rx_ws_out_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Number of delay cycles for BCK signal out of the receiver based on I2S0_CLK. 0: delayed by 0 cycle. 1: delayed by 1 cycle. 2: delayed by 2 cycles. 3: delayed by 3 cycles."]
    #[inline(always)]
    pub fn rx_bck_out_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, OUT_DELAY, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bit 20 - Set this bit to synchronize signals into the transmitter by two flip-flop synchronizer. 0: the signals will be firstly clocked by rising clock edge , then clocked by falling clock edge. 1: the signals will be firstly clocked by falling clock edge, then clocked by rising clock edge."]
    #[inline(always)]
    pub fn tx_dsync_sw(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to synchronize signals into the receiver by two flip-flop synchronizer. 0: the signals will be clocked by rising clock edge firstly, then clocked by falling clock edge. 1: the signals will be clocked by falling clock edge firstly, then clocked by rising clock edge."]
    #[inline(always)]
    pub fn rx_dsync_sw(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23 - Number of delay cycles for data valid flag based on I2S0_CLK. 0: delayed by 1.5 cycles. 1: delayed by 2.5 cycles. 2: delayed by 3.5 cycles. 3: delayed by 4.5 cycles."]
    #[inline(always)]
    pub fn data_enable_delay(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2, IN_DELAY, crate::Safe>>::new(self, 22)
    }
    #[doc = "Bit 24 - Set this bit to invert BCK signal input to the slave transmitter."]
    #[inline(always)]
    pub fn tx_bck_in_inv(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 24)
    }
}
#[doc = "`TIMING` register"]
pub struct TIMING_SPEC;
unsafe impl crate::RegisterSpec for TIMING_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

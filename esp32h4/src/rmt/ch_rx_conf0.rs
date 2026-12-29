#[doc = "Register `CH%s_RX_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_RX_CONF0` writer"]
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
    #[doc = "Bits 0:7 - Configures the clock divider of channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn div_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:22 - Configures RX threshold. \\\\ When no edge is detected on the input signal for continuous clock cycles longer than this field value, the receiver stops receiving data.\\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn idle_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x7fff) as u16)
    }
    #[doc = "Bits 23:25 - Configures the maximum number of memory blocks allocated to channel %s."]
    #[inline(always)]
    pub fn mem_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 28 - Configures whether to enable carrier modulation on output signal for channel %s. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn carrier_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures the position of carrier wave for channel %s. \\\\ 0: Add carrier wave on low level\\\\ 1: Add carrier wave on high level\\\\"]
    #[inline(always)]
    pub fn carrier_out_lv(&self) -> crate::BitReader<CARRIER_OUT_LV> {
        <crate::BitReader<CARRIER_OUT_LV>>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the clock divider of channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn div_cnt(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:22 - Configures RX threshold. \\\\ When no edge is detected on the input signal for continuous clock cycles longer than this field value, the receiver stops receiving data.\\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn idle_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 15, u16> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 15, u16>>::new(self, 8)
    }
    #[doc = "Bits 23:25 - Configures the maximum number of memory blocks allocated to channel %s."]
    #[inline(always)]
    pub fn mem_size(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 28 - Configures whether to enable carrier modulation on output signal for channel %s. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn carrier_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures the position of carrier wave for channel %s. \\\\ 0: Add carrier wave on low level\\\\ 1: Add carrier wave on high level\\\\"]
    #[inline(always)]
    pub fn carrier_out_lv(&mut self) -> crate::BitWriter<'_, CH_RX_CONF0_SPEC, CARRIER_OUT_LV> {
        <crate::BitWriter<'_, CH_RX_CONF0_SPEC, CARRIER_OUT_LV>>::new(self, 29)
    }
}
#[doc = "`CH%s_RX_CONF0` register"]
pub struct CH_RX_CONF0_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x30ff_ff02;
}

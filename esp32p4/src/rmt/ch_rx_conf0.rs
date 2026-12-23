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
#[doc = "This bit is used to configure the position of carrier wave for CHANNEL%s.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CARRIER_LEVEL {
    #[doc = "0: Demodulate carrier wave on low level."]
    Low  = 0,
    #[doc = "1: Demodulate carrier wave on high level."]
    High = 1,
}
impl From<CARRIER_LEVEL> for bool {
    #[inline(always)]
    fn from(variant: CARRIER_LEVEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CARRIER_LEVEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CARRIER_LEVEL {
        match self.bits {
            false => CARRIER_LEVEL::Low,
            true => CARRIER_LEVEL::High,
        }
    }
    #[doc = "Demodulate carrier wave on low level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == CARRIER_LEVEL::Low
    }
    #[doc = "Demodulate carrier wave on high level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == CARRIER_LEVEL::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CARRIER_LEVEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Demodulate carrier wave on low level."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(CARRIER_LEVEL::Low)
    }
    #[doc = "Demodulate carrier wave on high level."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(CARRIER_LEVEL::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - This register is used to configure the divider for clock of CHANNEL%s."]
    #[inline(always)]
    pub fn div_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:22 - When no edge is detected on the input signal and continuous clock cycles is longer than this register value, received process is finished."]
    #[inline(always)]
    pub fn idle_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x7fff) as u16)
    }
    #[doc = "Bits 24:27 - This register is used to configure the maximum size of memory allocated to CHANNEL%s."]
    #[inline(always)]
    pub fn mem_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - This is the carrier modulation enable-control bit for CHANNEL%s."]
    #[inline(always)]
    pub fn carrier_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - This bit is used to configure the position of carrier wave for CHANNEL%s."]
    #[inline(always)]
    pub fn carrier_out_lv(&self) -> crate::BitReader<CARRIER_LEVEL> {
        <crate::BitReader<CARRIER_LEVEL>>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - This register is used to configure the divider for clock of CHANNEL%s."]
    #[inline(always)]
    pub fn div_cnt(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:22 - When no edge is detected on the input signal and continuous clock cycles is longer than this register value, received process is finished."]
    #[inline(always)]
    pub fn idle_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 15, u16> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 15, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:27 - This register is used to configure the maximum size of memory allocated to CHANNEL%s."]
    #[inline(always)]
    pub fn mem_size(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 4> {
        <crate::FieldWriter<'_, CH_RX_CONF0_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bit 28 - This is the carrier modulation enable-control bit for CHANNEL%s."]
    #[inline(always)]
    pub fn carrier_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - This bit is used to configure the position of carrier wave for CHANNEL%s."]
    #[inline(always)]
    pub fn carrier_out_lv(&mut self) -> crate::BitWriter<'_, CH_RX_CONF0_SPEC, CARRIER_LEVEL> {
        <crate::BitWriter<'_, CH_RX_CONF0_SPEC, CARRIER_LEVEL>>::new(self, 29)
    }
}
#[doc = "`CH%s_RX_CONF0` register"]
pub struct CH_RX_CONF0_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x317f_ff02;
}

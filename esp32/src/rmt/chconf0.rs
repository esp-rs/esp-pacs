#[doc = "Register `CH%sCONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%sCONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit is used to configure the way carrier wave is modulated for channel0.1'b1:transmit on low output level 1'b0:transmit on high output level.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CARRIER_OUT_LV {
    #[doc = "0: Modulate carrier on low output level."]
    Low  = 0,
    #[doc = "1: Modulate carrier on high output level."]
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
    #[doc = "Modulate carrier on low output level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == CARRIER_OUT_LV::Low
    }
    #[doc = "Modulate carrier on high output level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == CARRIER_OUT_LV::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CARRIER_OUT_LV>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Modulate carrier on low output level."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(CARRIER_OUT_LV::Low)
    }
    #[doc = "Modulate carrier on high output level."]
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
    #[doc = "Bits 0:7 - This register is used to configure the frequency divider's factor in channel0."]
    #[inline(always)]
    pub fn div_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:23 - In receive mode when no edge is detected on the input signal for longer than reg_idle_thres_ch0 then the receive process is done."]
    #[inline(always)]
    pub fn idle_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:27 - This register is used to configure the the amount of memory blocks allocated to channel0."]
    #[inline(always)]
    pub fn mem_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - This is the carrier modulation enable control bit for channel0."]
    #[inline(always)]
    pub fn carrier_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - This bit is used to configure the way carrier wave is modulated for channel0.1'b1:transmit on low output level 1'b0:transmit on high output level."]
    #[inline(always)]
    pub fn carrier_out_lv(&self) -> crate::BitReader<CARRIER_OUT_LV> {
        <crate::BitReader<CARRIER_OUT_LV>>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - This bit is used to reduce power consumed by mem. 1:mem is in low power state."]
    #[inline(always)]
    pub fn mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - This bit is used to control clock.when software config RMT internal registers it controls the register clock."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - This register is used to configure the frequency divider's factor in channel0."]
    #[inline(always)]
    pub fn div_cnt(&mut self) -> crate::FieldWriter<'_, CHCONF0_SPEC, 8> {
        <crate::FieldWriter<'_, CHCONF0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:23 - In receive mode when no edge is detected on the input signal for longer than reg_idle_thres_ch0 then the receive process is done."]
    #[inline(always)]
    pub fn idle_thres(&mut self) -> crate::FieldWriter<'_, CHCONF0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CHCONF0_SPEC, 16, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:27 - This register is used to configure the the amount of memory blocks allocated to channel0."]
    #[inline(always)]
    pub fn mem_size(&mut self) -> crate::FieldWriter<'_, CHCONF0_SPEC, 4> {
        <crate::FieldWriter<'_, CHCONF0_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bit 28 - This is the carrier modulation enable control bit for channel0."]
    #[inline(always)]
    pub fn carrier_en(&mut self) -> crate::BitWriter<'_, CHCONF0_SPEC> {
        <crate::BitWriter<'_, CHCONF0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - This bit is used to configure the way carrier wave is modulated for channel0.1'b1:transmit on low output level 1'b0:transmit on high output level."]
    #[inline(always)]
    pub fn carrier_out_lv(&mut self) -> crate::BitWriter<'_, CHCONF0_SPEC, CARRIER_OUT_LV> {
        <crate::BitWriter<'_, CHCONF0_SPEC, CARRIER_OUT_LV>>::new(self, 29)
    }
    #[doc = "Bit 30 - This bit is used to reduce power consumed by mem. 1:mem is in low power state."]
    #[inline(always)]
    pub fn mem_pd(&mut self) -> crate::BitWriter<'_, CHCONF0_SPEC> {
        <crate::BitWriter<'_, CHCONF0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - This bit is used to control clock.when software config RMT internal registers it controls the register clock."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CHCONF0_SPEC> {
        <crate::BitWriter<'_, CHCONF0_SPEC>>::new(self, 31)
    }
}
#[doc = "`CH%sCONF0` register"]
pub struct CHCONF0_SPEC;
unsafe impl crate::RegisterSpec for CHCONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3110_0002;
}

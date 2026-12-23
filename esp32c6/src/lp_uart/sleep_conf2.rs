#[doc = "Register `SLEEP_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLEEP_CONF2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register is used to select wake up mode. 0: RXD toggling to wake up. 1: received data number larger than\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WK_MODE_SEL {
    #[doc = "0: Wake up after RXD toggling reaches active threshold."]
    ActiveThreshold = 0,
    #[doc = "1: Wake up when RX FIFO data exceeds threshold."]
    FifoThreshold   = 1,
    #[doc = "2: Wake up when a start bit is detected."]
    StartBit        = 2,
    #[doc = "3: Wake up when the configured character sequence is detected."]
    CharSeq         = 3,
}
impl From<WK_MODE_SEL> for u8 {
    #[inline(always)]
    fn from(variant: WK_MODE_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WK_MODE_SEL {
    type Ux = u8;
}
impl crate::IsEnum for WK_MODE_SEL {}
impl crate::FieldReader<WK_MODE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WK_MODE_SEL {
        match self.bits {
            0 => WK_MODE_SEL::ActiveThreshold,
            1 => WK_MODE_SEL::FifoThreshold,
            2 => WK_MODE_SEL::StartBit,
            3 => WK_MODE_SEL::CharSeq,
            _ => unreachable!(),
        }
    }
    #[doc = "Wake up after RXD toggling reaches active threshold."]
    #[inline(always)]
    pub fn is_active_threshold(&self) -> bool {
        *self == WK_MODE_SEL::ActiveThreshold
    }
    #[doc = "Wake up when RX FIFO data exceeds threshold."]
    #[inline(always)]
    pub fn is_fifo_threshold(&self) -> bool {
        *self == WK_MODE_SEL::FifoThreshold
    }
    #[doc = "Wake up when a start bit is detected."]
    #[inline(always)]
    pub fn is_start_bit(&self) -> bool {
        *self == WK_MODE_SEL::StartBit
    }
    #[doc = "Wake up when the configured character sequence is detected."]
    #[inline(always)]
    pub fn is_char_seq(&self) -> bool {
        *self == WK_MODE_SEL::CharSeq
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WK_MODE_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Wake up after RXD toggling reaches active threshold."]
    #[inline(always)]
    pub fn active_threshold(self) -> &'a mut REG::W {
        self.variant(WK_MODE_SEL::ActiveThreshold)
    }
    #[doc = "Wake up when RX FIFO data exceeds threshold."]
    #[inline(always)]
    pub fn fifo_threshold(self) -> &'a mut REG::W {
        self.variant(WK_MODE_SEL::FifoThreshold)
    }
    #[doc = "Wake up when a start bit is detected."]
    #[inline(always)]
    pub fn start_bit(self) -> &'a mut REG::W {
        self.variant(WK_MODE_SEL::StartBit)
    }
    #[doc = "Wake up when the configured character sequence is detected."]
    #[inline(always)]
    pub fn char_seq(self) -> &'a mut REG::W {
        self.variant(WK_MODE_SEL::CharSeq)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:9 - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
    #[inline(always)]
    pub fn active_threshold(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 13:17 - In wake up mode 1 this field is used to set the received data number threshold to wake up chip."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
    #[doc = "Bits 18:20 - This register is used to select number of wake up char."]
    #[inline(always)]
    pub fn wk_char_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:25 - This register is used to mask wake up char."]
    #[inline(always)]
    pub fn wk_char_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x1f) as u8)
    }
    #[doc = "Bits 26:27 - This register is used to select wake up mode. 0: RXD toggling to wake up. 1: received data number larger than"]
    #[inline(always)]
    pub fn wk_mode_sel(&self) -> crate::FieldReader<WK_MODE_SEL> {
        <crate::FieldReader<WK_MODE_SEL>>::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
    #[inline(always)]
    pub fn active_threshold(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 13:17 - In wake up mode 1 this field is used to set the received data number threshold to wake up chip."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5>>::new(self, 13)
    }
    #[doc = "Bits 18:20 - This register is used to select number of wake up char."]
    #[inline(always)]
    pub fn wk_char_num(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 3> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:25 - This register is used to mask wake up char."]
    #[inline(always)]
    pub fn wk_char_mask(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5>>::new(self, 21)
    }
    #[doc = "Bits 26:27 - This register is used to select wake up mode. 0: RXD toggling to wake up. 1: received data number larger than"]
    #[inline(always)]
    pub fn wk_mode_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2, WK_MODE_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2, WK_MODE_SEL, crate::Safe>>::new(self, 26)
    }
}
#[doc = "`SLEEP_CONF2` register"]
pub struct SLEEP_CONF2_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0014_20f0;
}

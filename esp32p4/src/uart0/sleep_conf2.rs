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
pub enum WAKEUP_MODE {
    #[doc = "0: Wake up after RXD toggles exceed active threshold."]
    ActiveThreshold = 0,
    #[doc = "1: Wake up when RX FIFO bytes exceed wakeup threshold."]
    FifoThreshold   = 1,
    #[doc = "2: Wake up on start bit detection."]
    StartBit        = 2,
    #[doc = "3: Wake up on matching wakeup character sequence."]
    CharSeq         = 3,
}
impl From<WAKEUP_MODE> for u8 {
    #[inline(always)]
    fn from(variant: WAKEUP_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WAKEUP_MODE {
    type Ux = u8;
}
impl crate::IsEnum for WAKEUP_MODE {}
impl crate::FieldReader<WAKEUP_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WAKEUP_MODE {
        match self.bits {
            0 => WAKEUP_MODE::ActiveThreshold,
            1 => WAKEUP_MODE::FifoThreshold,
            2 => WAKEUP_MODE::StartBit,
            3 => WAKEUP_MODE::CharSeq,
            _ => unreachable!(),
        }
    }
    #[doc = "Wake up after RXD toggles exceed active threshold."]
    #[inline(always)]
    pub fn is_active_threshold(&self) -> bool {
        *self == WAKEUP_MODE::ActiveThreshold
    }
    #[doc = "Wake up when RX FIFO bytes exceed wakeup threshold."]
    #[inline(always)]
    pub fn is_fifo_threshold(&self) -> bool {
        *self == WAKEUP_MODE::FifoThreshold
    }
    #[doc = "Wake up on start bit detection."]
    #[inline(always)]
    pub fn is_start_bit(&self) -> bool {
        *self == WAKEUP_MODE::StartBit
    }
    #[doc = "Wake up on matching wakeup character sequence."]
    #[inline(always)]
    pub fn is_char_seq(&self) -> bool {
        *self == WAKEUP_MODE::CharSeq
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WAKEUP_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Wake up after RXD toggles exceed active threshold."]
    #[inline(always)]
    pub fn active_threshold(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::ActiveThreshold)
    }
    #[doc = "Wake up when RX FIFO bytes exceed wakeup threshold."]
    #[inline(always)]
    pub fn fifo_threshold(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::FifoThreshold)
    }
    #[doc = "Wake up on start bit detection."]
    #[inline(always)]
    pub fn start_bit(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::StartBit)
    }
    #[doc = "Wake up on matching wakeup character sequence."]
    #[inline(always)]
    pub fn char_seq(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::CharSeq)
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
    #[doc = "Bits 10:17 - In wake up mode 1 this field is used to set the received data number threshold to wake up chip."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0xff) as u8)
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
    pub fn wk_mode_sel(&self) -> crate::FieldReader<WAKEUP_MODE> {
        <crate::FieldReader<WAKEUP_MODE>>::new(((self.bits >> 26) & 3) as u8)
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
    #[doc = "Bits 10:17 - In wake up mode 1 this field is used to set the received data number threshold to wake up chip."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 8>>::new(self, 10)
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
    ) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2, WAKEUP_MODE, crate::Safe> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2, WAKEUP_MODE, crate::Safe>>::new(self, 26)
    }
}
#[doc = "`SLEEP_CONF2` register"]
pub struct SLEEP_CONF2_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0014_04f0;
}

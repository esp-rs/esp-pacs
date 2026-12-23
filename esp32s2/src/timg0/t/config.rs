#[doc = "Register `CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: Use XTAL_CLK as the source clock of timer group. 0: Use APB_CLK as the source clock of timer group.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum USE_XTAL {
    #[doc = "0: APB_CLK."]
    Apb  = 0,
    #[doc = "1: XTAL_CLK."]
    Xtal = 1,
}
impl From<USE_XTAL> for bool {
    #[inline(always)]
    fn from(variant: USE_XTAL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<USE_XTAL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> USE_XTAL {
        match self.bits {
            false => USE_XTAL::Apb,
            true => USE_XTAL::Xtal,
        }
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn is_apb(&self) -> bool {
        *self == USE_XTAL::Apb
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == USE_XTAL::Xtal
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, USE_XTAL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn apb(self) -> &'a mut REG::W {
        self.variant(USE_XTAL::Apb)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(USE_XTAL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 9 - 1: Use XTAL_CLK as the source clock of timer group. 0: Use APB_CLK as the source clock of timer group."]
    #[inline(always)]
    pub fn use_xtal(&self) -> crate::BitReader<USE_XTAL> {
        <crate::BitReader<USE_XTAL>>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - When set, the alarm is enabled. This bit is automatically cleared once an alarm occurs."]
    #[inline(always)]
    pub fn alarm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - When set, an alarm will generate a level type interrupt."]
    #[inline(always)]
    pub fn level_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - When set, an alarm will generate an edge type interrupt."]
    #[inline(always)]
    pub fn edge_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:28 - Timer %s clock (T%s_clk) prescaler value."]
    #[inline(always)]
    pub fn divider(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0xffff) as u16)
    }
    #[doc = "Bit 29 - When set, timer %s auto-reload at alarm is enabled."]
    #[inline(always)]
    pub fn autoreload(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - When set, the timer %s time-base counter will increment every clock tick. When cleared, the timer %s time-base counter will decrement."]
    #[inline(always)]
    pub fn increase(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - When set, the timer %s time-base counter is enabled."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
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
    #[doc = "Bit 9 - 1: Use XTAL_CLK as the source clock of timer group. 0: Use APB_CLK as the source clock of timer group."]
    #[inline(always)]
    pub fn use_xtal(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC, USE_XTAL> {
        <crate::BitWriter<'_, CONFIG_SPEC, USE_XTAL>>::new(self, 9)
    }
    #[doc = "Bit 10 - When set, the alarm is enabled. This bit is automatically cleared once an alarm occurs."]
    #[inline(always)]
    pub fn alarm_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - When set, an alarm will generate a level type interrupt."]
    #[inline(always)]
    pub fn level_int_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - When set, an alarm will generate an edge type interrupt."]
    #[inline(always)]
    pub fn edge_int_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:28 - Timer %s clock (T%s_clk) prescaler value."]
    #[inline(always)]
    pub fn divider(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 16, u16>>::new(self, 13)
    }
    #[doc = "Bit 29 - When set, timer %s auto-reload at alarm is enabled."]
    #[inline(always)]
    pub fn autoreload(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - When set, the timer %s time-base counter will increment every clock tick. When cleared, the timer %s time-base counter will decrement."]
    #[inline(always)]
    pub fn increase(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - When set, the timer %s time-base counter is enabled."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`CONFIG` register"]
pub struct CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000_2000;
}

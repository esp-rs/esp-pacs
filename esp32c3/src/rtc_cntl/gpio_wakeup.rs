#[doc = "Register `GPIO_WAKEUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPIO_WAKEUP` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "configure gpio wakeup type\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum INT_TYPE {
    #[doc = "0: Disable RTC GPIO wakeup interrupt."]
    Disable   = 0,
    #[doc = "1: Trigger on rising edge."]
    PosEdge   = 1,
    #[doc = "2: Trigger on falling edge."]
    NegEdge   = 2,
    #[doc = "3: Trigger on any edge."]
    AnyEdge   = 3,
    #[doc = "4: Trigger on low level."]
    LowLevel  = 4,
    #[doc = "5: Trigger on high level."]
    HighLevel = 5,
}
impl From<INT_TYPE> for u8 {
    #[inline(always)]
    fn from(variant: INT_TYPE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for INT_TYPE {
    type Ux = u8;
}
impl crate::IsEnum for INT_TYPE {}
impl crate::FieldReader<INT_TYPE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<INT_TYPE> {
        match self.bits {
            0 => Some(INT_TYPE::Disable),
            1 => Some(INT_TYPE::PosEdge),
            2 => Some(INT_TYPE::NegEdge),
            3 => Some(INT_TYPE::AnyEdge),
            4 => Some(INT_TYPE::LowLevel),
            5 => Some(INT_TYPE::HighLevel),
            _ => None,
        }
    }
    #[doc = "Disable RTC GPIO wakeup interrupt."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == INT_TYPE::Disable
    }
    #[doc = "Trigger on rising edge."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == INT_TYPE::PosEdge
    }
    #[doc = "Trigger on falling edge."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == INT_TYPE::NegEdge
    }
    #[doc = "Trigger on any edge."]
    #[inline(always)]
    pub fn is_any_edge(&self) -> bool {
        *self == INT_TYPE::AnyEdge
    }
    #[doc = "Trigger on low level."]
    #[inline(always)]
    pub fn is_low_level(&self) -> bool {
        *self == INT_TYPE::LowLevel
    }
    #[doc = "Trigger on high level."]
    #[inline(always)]
    pub fn is_high_level(&self) -> bool {
        *self == INT_TYPE::HighLevel
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, INT_TYPE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disable RTC GPIO wakeup interrupt."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::Disable)
    }
    #[doc = "Trigger on rising edge."]
    #[inline(always)]
    pub fn pos_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::PosEdge)
    }
    #[doc = "Trigger on falling edge."]
    #[inline(always)]
    pub fn neg_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::NegEdge)
    }
    #[doc = "Trigger on any edge."]
    #[inline(always)]
    pub fn any_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::AnyEdge)
    }
    #[doc = "Trigger on low level."]
    #[inline(always)]
    pub fn low_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::LowLevel)
    }
    #[doc = "Trigger on high level."]
    #[inline(always)]
    pub fn high_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::HighLevel)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - rtc gpio wakeup flag"]
    #[inline(always)]
    pub fn gpio_wakeup_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - clear rtc gpio wakeup flag"]
    #[inline(always)]
    pub fn gpio_wakeup_status_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - enable rtc io clk gate"]
    #[inline(always)]
    pub fn gpio_pin_clk_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin5_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin4_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:16 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin3_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bits 17:19 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin2_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin1_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin0_int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26 - enable wakeup from rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - enable wakeup from rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - enable wakeup from rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - enable wakeup from rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable wakeup from rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable wakeup from rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_wakeup_enable(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - clear rtc gpio wakeup flag"]
    #[inline(always)]
    pub fn gpio_wakeup_status_clr(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - enable rtc io clk gate"]
    #[inline(always)]
    pub fn gpio_pin_clk_gate(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:10 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin5_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin4_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 11)
    }
    #[doc = "Bits 14:16 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin3_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 14)
    }
    #[doc = "Bits 17:19 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin2_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 17)
    }
    #[doc = "Bits 20:22 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin1_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 20)
    }
    #[doc = "Bits 23:25 - configure gpio wakeup type"]
    #[inline(always)]
    pub fn gpio_pin0_int_type(&mut self) -> crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, GPIO_WAKEUP_SPEC, 3, INT_TYPE>>::new(self, 23)
    }
    #[doc = "Bit 26 - enable wakeup from rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - enable wakeup from rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - enable wakeup from rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - enable wakeup from rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - enable wakeup from rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable wakeup from rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_wakeup_enable(&mut self) -> crate::BitWriter<'_, GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, GPIO_WAKEUP_SPEC>>::new(self, 31)
    }
}
#[doc = "`GPIO_WAKEUP` register"]
pub struct GPIO_WAKEUP_SPEC;
unsafe impl crate::RegisterSpec for GPIO_WAKEUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

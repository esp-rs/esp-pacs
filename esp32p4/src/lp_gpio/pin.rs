#[doc = "Register `PIN%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIN%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum INT_TYPE {
    #[doc = "0: LP GPIO interrupt disabled."]
    Disabled    = 0,
    #[doc = "1: Rising edge trigger."]
    RisingEdge  = 1,
    #[doc = "2: Falling edge trigger."]
    FallingEdge = 2,
    #[doc = "3: Any edge trigger."]
    AnyEdge     = 3,
    #[doc = "4: Low level trigger."]
    LowLevel    = 4,
    #[doc = "5: High level trigger."]
    HighLevel   = 5,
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
            0 => Some(INT_TYPE::Disabled),
            1 => Some(INT_TYPE::RisingEdge),
            2 => Some(INT_TYPE::FallingEdge),
            3 => Some(INT_TYPE::AnyEdge),
            4 => Some(INT_TYPE::LowLevel),
            5 => Some(INT_TYPE::HighLevel),
            _ => None,
        }
    }
    #[doc = "LP GPIO interrupt disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == INT_TYPE::Disabled
    }
    #[doc = "Rising edge trigger."]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == INT_TYPE::RisingEdge
    }
    #[doc = "Falling edge trigger."]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == INT_TYPE::FallingEdge
    }
    #[doc = "Any edge trigger."]
    #[inline(always)]
    pub fn is_any_edge(&self) -> bool {
        *self == INT_TYPE::AnyEdge
    }
    #[doc = "Low level trigger."]
    #[inline(always)]
    pub fn is_low_level(&self) -> bool {
        *self == INT_TYPE::LowLevel
    }
    #[doc = "High level trigger."]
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
    #[doc = "LP GPIO interrupt disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::Disabled)
    }
    #[doc = "Rising edge trigger."]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::RisingEdge)
    }
    #[doc = "Falling edge trigger."]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::FallingEdge)
    }
    #[doc = "Any edge trigger."]
    #[inline(always)]
    pub fn any_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::AnyEdge)
    }
    #[doc = "Low level trigger."]
    #[inline(always)]
    pub fn low_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::LowLevel)
    }
    #[doc = "High level trigger."]
    #[inline(always)]
    pub fn high_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::HighLevel)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PAD_DRIVER {
    #[doc = "0: Normal push-pull output."]
    Normal    = 0,
    #[doc = "1: Open-drain output."]
    OpenDrain = 1,
}
impl From<PAD_DRIVER> for bool {
    #[inline(always)]
    fn from(variant: PAD_DRIVER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PAD_DRIVER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_DRIVER {
        match self.bits {
            false => PAD_DRIVER::Normal,
            true => PAD_DRIVER::OpenDrain,
        }
    }
    #[doc = "Normal push-pull output."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == PAD_DRIVER::Normal
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == PAD_DRIVER::OpenDrain
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PAD_DRIVER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Normal push-pull output."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut REG::W {
        self.variant(PAD_DRIVER::Normal)
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(PAD_DRIVER::OpenDrain)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Reserved"]
    #[inline(always)]
    pub fn int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn pad_driver(&self) -> crate::BitReader<PAD_DRIVER> {
        <crate::BitReader<PAD_DRIVER>>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn wakeup_enable(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:3 - Reserved"]
    #[inline(always)]
    pub fn int_type(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, PIN_SPEC, 3, INT_TYPE>>::new(self, 1)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn pad_driver(&mut self) -> crate::BitWriter<'_, PIN_SPEC, PAD_DRIVER> {
        <crate::BitWriter<'_, PIN_SPEC, PAD_DRIVER>>::new(self, 4)
    }
    #[doc = "Bit 5 - need des"]
    #[inline(always)]
    pub fn edge_wakeup_clr(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 5)
    }
}
#[doc = "`PIN%s` register"]
pub struct PIN_SPEC;
unsafe impl crate::RegisterSpec for PIN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

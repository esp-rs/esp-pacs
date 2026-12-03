#[doc = "Register `CAP_CH%s_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAP_CH%s_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Describes which edges to trigger a capture event\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MODE {
    #[doc = "0: Capture nothing"]
    None        = 0,
    #[doc = "1: Capture falling edges"]
    FallingEdge = 1,
    #[doc = "2: Capture rising edges"]
    RisingEdge  = 2,
    #[doc = "3: Capture any edges"]
    AnyEdge     = 3,
}
impl From<MODE> for u8 {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MODE {
    type Ux = u8;
}
impl crate::IsEnum for MODE {}
impl crate::FieldReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE {
        match self.bits {
            0 => MODE::None,
            1 => MODE::FallingEdge,
            2 => MODE::RisingEdge,
            3 => MODE::AnyEdge,
            _ => unreachable!(),
        }
    }
    #[doc = "Capture nothing"]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == MODE::None
    }
    #[doc = "Capture falling edges"]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == MODE::FallingEdge
    }
    #[doc = "Capture rising edges"]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == MODE::RisingEdge
    }
    #[doc = "Capture any edges"]
    #[inline(always)]
    pub fn is_any_edge(&self) -> bool {
        *self == MODE::AnyEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Capture nothing"]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(MODE::None)
    }
    #[doc = "Capture falling edges"]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(MODE::FallingEdge)
    }
    #[doc = "Capture rising edges"]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut REG::W {
        self.variant(MODE::RisingEdge)
    }
    #[doc = "Capture any edges"]
    #[inline(always)]
    pub fn any_edge(self) -> &'a mut REG::W {
        self.variant(MODE::AnyEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether or not to enable capture on channel %s.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Describes which edges to trigger a capture event"]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader<MODE> {
        <crate::FieldReader<MODE>>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:10 - Configures prescale value on possitive edge of CAP%s. Prescale value = PWM_CAP%s_PRESCALE + 1"]
    #[inline(always)]
    pub fn prescale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bit 11 - Configures whether or not to invert CAP%s from GPIO matrix before prescale.\\\\0: Normal\\\\1: Invert"]
    #[inline(always)]
    pub fn in_invert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable capture on channel %s.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, CAP_CH_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_CH_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - Describes which edges to trigger a capture event"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, CAP_CH_CFG_SPEC, 2, MODE, crate::Safe> {
        <crate::FieldWriter<'_, CAP_CH_CFG_SPEC, 2, MODE, crate::Safe>>::new(self, 1)
    }
    #[doc = "Bits 3:10 - Configures prescale value on possitive edge of CAP%s. Prescale value = PWM_CAP%s_PRESCALE + 1"]
    #[inline(always)]
    pub fn prescale(&mut self) -> crate::FieldWriter<'_, CAP_CH_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CAP_CH_CFG_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bit 11 - Configures whether or not to invert CAP%s from GPIO matrix before prescale.\\\\0: Normal\\\\1: Invert"]
    #[inline(always)]
    pub fn in_invert(&mut self) -> crate::BitWriter<'_, CAP_CH_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_CH_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures the generation of software capture.\\\\0: Invalid, No effect\\\\1: Trigger a software forced capture on channel %s"]
    #[inline(always)]
    pub fn sw(&mut self) -> crate::BitWriter<'_, CAP_CH_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_CH_CFG_SPEC>>::new(self, 12)
    }
}
#[doc = "`CAP_CH%s_CFG` register"]
pub struct CAP_CH_CFG_SPEC;
unsafe impl crate::RegisterSpec for CAP_CH_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

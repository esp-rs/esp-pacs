#[doc = "Register `GEN%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures action on PWM%s A triggered by event TEZ when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GEN_ACTION {
    #[doc = "0: No change."]
    None   = 0,
    #[doc = "1: Output low."]
    Low    = 1,
    #[doc = "2: Output high."]
    High   = 2,
    #[doc = "3: Toggle output."]
    Toggle = 3,
}
impl From<GEN_ACTION> for u8 {
    #[inline(always)]
    fn from(variant: GEN_ACTION) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for GEN_ACTION {
    type Ux = u8;
}
impl crate::IsEnum for GEN_ACTION {}
impl crate::FieldReader<GEN_ACTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> GEN_ACTION {
        match self.bits {
            0 => GEN_ACTION::None,
            1 => GEN_ACTION::Low,
            2 => GEN_ACTION::High,
            3 => GEN_ACTION::Toggle,
            _ => unreachable!(),
        }
    }
    #[doc = "No change."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == GEN_ACTION::None
    }
    #[doc = "Output low."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == GEN_ACTION::Low
    }
    #[doc = "Output high."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == GEN_ACTION::High
    }
    #[doc = "Toggle output."]
    #[inline(always)]
    pub fn is_toggle(&self) -> bool {
        *self == GEN_ACTION::Toggle
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, GEN_ACTION, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No change."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(GEN_ACTION::None)
    }
    #[doc = "Output low."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(GEN_ACTION::Low)
    }
    #[doc = "Output high."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(GEN_ACTION::High)
    }
    #[doc = "Toggle output."]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut REG::W {
        self.variant(GEN_ACTION::Toggle)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures action on PWM%s A triggered by event TEZ when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utez(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Configures action on PWM%s A triggered by event TEP when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utep(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Configures action on PWM%s A triggered by event TEA when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utea(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Configures action on PWM%s A triggered by event TEB when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn uteb(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Configures action on PWM%s A triggered by event_t0 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut0(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Configures action on PWM%s A triggered by event_t1 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut1(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Configures action on PWM%s A triggered by event TEZ when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtez(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Configures action on PWM%s A triggered by event TEP when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtep(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Configures action on PWM%s A triggered by event TEA when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtea(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Configures action on PWM%s A triggered by event TEB when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dteb(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Configures action on PWM%s A triggered by event_t0 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt0(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Configures action on PWM%s A triggered by event_t1 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt1(&self) -> crate::FieldReader<GEN_ACTION> {
        <crate::FieldReader<GEN_ACTION>>::new(((self.bits >> 22) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures action on PWM%s A triggered by event TEZ when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utez(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Configures action on PWM%s A triggered by event TEP when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utep(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Configures action on PWM%s A triggered by event TEA when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utea(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Configures action on PWM%s A triggered by event TEB when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn uteb(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Configures action on PWM%s A triggered by event_t0 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut0(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Configures action on PWM%s A triggered by event_t1 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut1(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Configures action on PWM%s A triggered by event TEZ when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtez(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Configures action on PWM%s A triggered by event TEP when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtep(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Configures action on PWM%s A triggered by event TEA when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtea(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Configures action on PWM%s A triggered by event TEB when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dteb(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Configures action on PWM%s A triggered by event_t0 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt0(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - Configures action on PWM%s A triggered by event_t1 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt1(&mut self) -> crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, GEN_SPEC, 2, GEN_ACTION, crate::Safe>>::new(self, 22)
    }
}
#[doc = "`GEN%s` register"]
pub struct GEN_SPEC;
unsafe impl crate::RegisterSpec for GEN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

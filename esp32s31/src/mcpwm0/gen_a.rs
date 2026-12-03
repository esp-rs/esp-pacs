#[doc = "Register `GEN%s_A` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN%s_A` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures action on PWM%s A triggered by event TEZ when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utez(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Configures action on PWM%s A triggered by event TEP when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utep(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Configures action on PWM%s A triggered by event TEA when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utea(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Configures action on PWM%s A triggered by event TEB when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn uteb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Configures action on PWM%s A triggered by event_t0 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Configures action on PWM%s A triggered by event_t1 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Configures action on PWM%s A triggered by event TEZ when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtez(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Configures action on PWM%s A triggered by event TEP when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtep(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Configures action on PWM%s A triggered by event TEA when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtea(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Configures action on PWM%s A triggered by event TEB when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dteb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Configures action on PWM%s A triggered by event_t0 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Configures action on PWM%s A triggered by event_t1 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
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
    pub fn utez(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Configures action on PWM%s A triggered by event TEP when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utep(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Configures action on PWM%s A triggered by event TEA when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn utea(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Configures action on PWM%s A triggered by event TEB when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn uteb(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Configures action on PWM%s A triggered by event_t0 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut0(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Configures action on PWM%s A triggered by event_t1 when timer increasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn ut1(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Configures action on PWM%s A triggered by event TEZ when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtez(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Configures action on PWM%s A triggered by event TEP when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtep(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Configures action on PWM%s A triggered by event TEA when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dtea(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Configures action on PWM%s A triggered by event TEB when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dteb(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Configures action on PWM%s A triggered by event_t0 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt0(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - Configures action on PWM%s A triggered by event_t1 when timer decreasing.\\\\0: No change\\\\1: Low\\\\2: High\\\\3: Toggle"]
    #[inline(always)]
    pub fn dt1(&mut self) -> crate::FieldWriter<'_, GEN_A_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_A_SPEC, 2>>::new(self, 22)
    }
}
#[doc = "`GEN%s_A` register"]
pub struct GEN_A_SPEC;
unsafe impl crate::RegisterSpec for GEN_A_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

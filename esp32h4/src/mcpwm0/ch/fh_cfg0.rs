#[doc = "Register `FH_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FH_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures cycle-by-cycle mode action on PWM%s A when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FAULT_ACTION {
    #[doc = "0: Do nothing."]
    DoNothing = 0,
    #[doc = "1: Force low."]
    ForceLow  = 1,
    #[doc = "2: Force high."]
    ForceHigh = 2,
    #[doc = "3: Toggle output."]
    Toggle    = 3,
}
impl From<FAULT_ACTION> for u8 {
    #[inline(always)]
    fn from(variant: FAULT_ACTION) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FAULT_ACTION {
    type Ux = u8;
}
impl crate::IsEnum for FAULT_ACTION {}
impl crate::FieldReader<FAULT_ACTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> FAULT_ACTION {
        match self.bits {
            0 => FAULT_ACTION::DoNothing,
            1 => FAULT_ACTION::ForceLow,
            2 => FAULT_ACTION::ForceHigh,
            3 => FAULT_ACTION::Toggle,
            _ => unreachable!(),
        }
    }
    #[doc = "Do nothing."]
    #[inline(always)]
    pub fn is_do_nothing(&self) -> bool {
        *self == FAULT_ACTION::DoNothing
    }
    #[doc = "Force low."]
    #[inline(always)]
    pub fn is_force_low(&self) -> bool {
        *self == FAULT_ACTION::ForceLow
    }
    #[doc = "Force high."]
    #[inline(always)]
    pub fn is_force_high(&self) -> bool {
        *self == FAULT_ACTION::ForceHigh
    }
    #[doc = "Toggle output."]
    #[inline(always)]
    pub fn is_toggle(&self) -> bool {
        *self == FAULT_ACTION::Toggle
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, FAULT_ACTION, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Do nothing."]
    #[inline(always)]
    pub fn do_nothing(self) -> &'a mut REG::W {
        self.variant(FAULT_ACTION::DoNothing)
    }
    #[doc = "Force low."]
    #[inline(always)]
    pub fn force_low(self) -> &'a mut REG::W {
        self.variant(FAULT_ACTION::ForceLow)
    }
    #[doc = "Force high."]
    #[inline(always)]
    pub fn force_high(self) -> &'a mut REG::W {
        self.variant(FAULT_ACTION::ForceHigh)
    }
    #[doc = "Toggle output."]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut REG::W {
        self.variant(FAULT_ACTION::Toggle)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether or not to enable software force cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_sw_cbc(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not event_f2 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f2_cbc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not event_f1 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f1_cbc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not event_f0 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f0_cbc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable software force one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_sw_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not event_f2 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f2_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not event_f1 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f1_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not event_f0 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f0_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Configures cycle-by-cycle mode action on PWM%s A when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_cbc_d(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Configures cycle-by-cycle mode action on PWM%s A when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_cbc_u(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Configures one-shot mode action on PWM%s A when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_ost_d(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Configures one-shot mode action on PWM%s A when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_ost_u(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Configures cycle-by-cycle mode action on PWM%s B when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_cbc_d(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Configures cycle-by-cycle mode action on PWM%s B when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_cbc_u(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Configures one-shot mode action on PWM%s B when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_ost_d(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Configures one-shot mode action on PWM%s B when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_ost_u(&self) -> crate::FieldReader<FAULT_ACTION> {
        <crate::FieldReader<FAULT_ACTION>>::new(((self.bits >> 22) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable software force cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_sw_cbc(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not event_f2 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f2_cbc(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not event_f1 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f1_cbc(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not event_f0 will trigger cycle-by-cycle mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f0_cbc(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable software force one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_sw_ost(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not event_f2 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f2_ost(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not event_f1 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f1_ost(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not event_f0 will trigger one-shot mode action.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_f0_ost(&mut self) -> crate::BitWriter<'_, FH_CFG0_SPEC> {
        <crate::BitWriter<'_, FH_CFG0_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:9 - Configures cycle-by-cycle mode action on PWM%s A when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_cbc_d(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Configures cycle-by-cycle mode action on PWM%s A when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_cbc_u(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Configures one-shot mode action on PWM%s A when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_ost_d(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Configures one-shot mode action on PWM%s A when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_a_ost_u(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Configures cycle-by-cycle mode action on PWM%s B when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_cbc_d(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Configures cycle-by-cycle mode action on PWM%s B when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_cbc_u(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Configures one-shot mode action on PWM%s B when fault event occurs and timer is decreasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_ost_d(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - Configures one-shot mode action on PWM%s B when fault event occurs and timer is increasing.\\\\0: Do nothing\\\\1: Force low\\\\2: Force high\\\\3: Toggle"]
    #[inline(always)]
    pub fn tz_b_ost_u(
        &mut self,
    ) -> crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, FH_CFG0_SPEC, 2, FAULT_ACTION, crate::Safe>>::new(self, 22)
    }
}
#[doc = "`FH_CFG0` register"]
pub struct FH_CFG0_SPEC;
unsafe impl crate::RegisterSpec for FH_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

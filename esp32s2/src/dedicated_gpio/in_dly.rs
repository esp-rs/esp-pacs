#[doc = "Register `IN_DLY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_DLY` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configure GPIO%s input delay. 0: no delay. 1: one clock delay. 2: two clock delay. 3: three clock delay.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum INPUT_DELAY {
    #[doc = "0: No input delay."]
    NoDelay     = 0,
    #[doc = "1: One clock cycle input delay."]
    OneClock    = 1,
    #[doc = "2: Two clock cycles input delay."]
    TwoClocks   = 2,
    #[doc = "3: Three clock cycles input delay."]
    ThreeClocks = 3,
}
impl From<INPUT_DELAY> for u8 {
    #[inline(always)]
    fn from(variant: INPUT_DELAY) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for INPUT_DELAY {
    type Ux = u8;
}
impl crate::IsEnum for INPUT_DELAY {}
impl crate::FieldReader<INPUT_DELAY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> INPUT_DELAY {
        match self.bits {
            0 => INPUT_DELAY::NoDelay,
            1 => INPUT_DELAY::OneClock,
            2 => INPUT_DELAY::TwoClocks,
            3 => INPUT_DELAY::ThreeClocks,
            _ => unreachable!(),
        }
    }
    #[doc = "No input delay."]
    #[inline(always)]
    pub fn is_no_delay(&self) -> bool {
        *self == INPUT_DELAY::NoDelay
    }
    #[doc = "One clock cycle input delay."]
    #[inline(always)]
    pub fn is_one_clock(&self) -> bool {
        *self == INPUT_DELAY::OneClock
    }
    #[doc = "Two clock cycles input delay."]
    #[inline(always)]
    pub fn is_two_clocks(&self) -> bool {
        *self == INPUT_DELAY::TwoClocks
    }
    #[doc = "Three clock cycles input delay."]
    #[inline(always)]
    pub fn is_three_clocks(&self) -> bool {
        *self == INPUT_DELAY::ThreeClocks
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, INPUT_DELAY, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No input delay."]
    #[inline(always)]
    pub fn no_delay(self) -> &'a mut REG::W {
        self.variant(INPUT_DELAY::NoDelay)
    }
    #[doc = "One clock cycle input delay."]
    #[inline(always)]
    pub fn one_clock(self) -> &'a mut REG::W {
        self.variant(INPUT_DELAY::OneClock)
    }
    #[doc = "Two clock cycles input delay."]
    #[inline(always)]
    pub fn two_clocks(self) -> &'a mut REG::W {
        self.variant(INPUT_DELAY::TwoClocks)
    }
    #[doc = "Three clock cycles input delay."]
    #[inline(always)]
    pub fn three_clocks(self) -> &'a mut REG::W {
        self.variant(INPUT_DELAY::ThreeClocks)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Configure GPIO(0-7) input delay. 0: no delay. 1: one clock delay. 2: two clock delay. 3: three clock delay."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0` field.</div>"]
    #[inline(always)]
    pub fn ch(&self, n: u8) -> crate::FieldReader<INPUT_DELAY> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldReader<INPUT_DELAY>>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configure GPIO(0-7) input delay. 0: no delay. 1: one clock delay. 2: two clock delay. 3: three clock delay."]
    #[inline(always)]
    pub fn ch_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<INPUT_DELAY>> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configure GPIO(0-7) input delay. 0: no delay. 1: one clock delay. 2: two clock delay. 3: three clock delay."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0` field.</div>"]
    #[inline(always)]
    pub fn ch(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, IN_DLY_SPEC, 2, INPUT_DELAY, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, IN_DLY_SPEC, 2, INPUT_DELAY, crate::Safe>>::new(self, n * 2)
    }
}
#[doc = "`IN_DLY` register"]
pub struct IN_DLY_SPEC;
unsafe impl crate::RegisterSpec for IN_DLY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

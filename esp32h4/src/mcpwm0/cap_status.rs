#[doc = "Register `CAP_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Describes the last captured edge on channel%s.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CAP0_EDGE {
    #[doc = "0: Rising edge"]
    Rising  = 0,
    #[doc = "1: Falling edge"]
    Falling = 1,
}
impl From<CAP0_EDGE> for bool {
    #[inline(always)]
    fn from(variant: CAP0_EDGE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CAP0_EDGE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CAP0_EDGE {
        match self.bits {
            false => CAP0_EDGE::Rising,
            true => CAP0_EDGE::Falling,
        }
    }
    #[doc = "Rising edge"]
    #[inline(always)]
    pub fn is_rising(&self) -> bool {
        *self == CAP0_EDGE::Rising
    }
    #[doc = "Falling edge"]
    #[inline(always)]
    pub fn is_falling(&self) -> bool {
        *self == CAP0_EDGE::Falling
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Describes the last captured edge on channel(0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0_EDGE` field.</div>"]
    #[inline(always)]
    pub fn cap_edge(&self, n: u8) -> crate::BitReader<CAP0_EDGE> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader<CAP0_EDGE>>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Describes the last captured edge on channel(0-2)."]
    #[inline(always)]
    pub fn cap_edge_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader<CAP0_EDGE>> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
}
#[doc = "`CAP_STATUS` register"]
pub struct CAP_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CAP_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

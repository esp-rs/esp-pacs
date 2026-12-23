#[doc = "Register `INTR_RCGN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTR_RCGN` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configure channel %s interrupt generate mode. 0/1: do not generate interrupt. 2: low level trigger. 3: high level trigger. 4: falling edge trigger. 5: raising edge trigger. 6/7: falling and raising edge trigger.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum INTR_MODE {
    #[doc = "0: Do not generate interrupt."]
    Disable   = 0,
    #[doc = "2: Low level trigger."]
    LowLevel  = 2,
    #[doc = "3: High level trigger."]
    HighLevel = 3,
    #[doc = "4: Falling edge trigger."]
    NegEdge   = 4,
    #[doc = "5: Rising edge trigger."]
    PosEdge   = 5,
    #[doc = "6: Any edge trigger."]
    AnyEdge   = 6,
}
impl From<INTR_MODE> for u8 {
    #[inline(always)]
    fn from(variant: INTR_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for INTR_MODE {
    type Ux = u8;
}
impl crate::IsEnum for INTR_MODE {}
impl crate::FieldReader<INTR_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<INTR_MODE> {
        match self.bits {
            0 => Some(INTR_MODE::Disable),
            2 => Some(INTR_MODE::LowLevel),
            3 => Some(INTR_MODE::HighLevel),
            4 => Some(INTR_MODE::NegEdge),
            5 => Some(INTR_MODE::PosEdge),
            6 => Some(INTR_MODE::AnyEdge),
            _ => None,
        }
    }
    #[doc = "Do not generate interrupt."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == INTR_MODE::Disable
    }
    #[doc = "Low level trigger."]
    #[inline(always)]
    pub fn is_low_level(&self) -> bool {
        *self == INTR_MODE::LowLevel
    }
    #[doc = "High level trigger."]
    #[inline(always)]
    pub fn is_high_level(&self) -> bool {
        *self == INTR_MODE::HighLevel
    }
    #[doc = "Falling edge trigger."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == INTR_MODE::NegEdge
    }
    #[doc = "Rising edge trigger."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == INTR_MODE::PosEdge
    }
    #[doc = "Any edge trigger."]
    #[inline(always)]
    pub fn is_any_edge(&self) -> bool {
        *self == INTR_MODE::AnyEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, INTR_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Do not generate interrupt."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::Disable)
    }
    #[doc = "Low level trigger."]
    #[inline(always)]
    pub fn low_level(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::LowLevel)
    }
    #[doc = "High level trigger."]
    #[inline(always)]
    pub fn high_level(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::HighLevel)
    }
    #[doc = "Falling edge trigger."]
    #[inline(always)]
    pub fn neg_edge(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::NegEdge)
    }
    #[doc = "Rising edge trigger."]
    #[inline(always)]
    pub fn pos_edge(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::PosEdge)
    }
    #[doc = "Any edge trigger."]
    #[inline(always)]
    pub fn any_edge(self) -> &'a mut REG::W {
        self.variant(INTR_MODE::AnyEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Configure channel (0-7) interrupt generate mode. 0/1: do not generate interrupt. 2: low level trigger. 3: high level trigger. 4: falling edge trigger. 5: raising edge trigger. 6/7: falling and raising edge trigger."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `INTR_MODE_CH0` field.</div>"]
    #[inline(always)]
    pub fn intr_mode_ch(&self, n: u8) -> crate::FieldReader<INTR_MODE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldReader<INTR_MODE>>::new(((self.bits >> (n * 3)) & 7) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configure channel (0-7) interrupt generate mode. 0/1: do not generate interrupt. 2: low level trigger. 3: high level trigger. 4: falling edge trigger. 5: raising edge trigger. 6/7: falling and raising edge trigger."]
    #[inline(always)]
    pub fn intr_mode_ch_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<INTR_MODE>> {
        crate::FieldArrayIter::new(self.bits, 0, 3, 7, 8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configure channel (0-7) interrupt generate mode. 0/1: do not generate interrupt. 2: low level trigger. 3: high level trigger. 4: falling edge trigger. 5: raising edge trigger. 6/7: falling and raising edge trigger."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `INTR_MODE_CH0` field.</div>"]
    #[inline(always)]
    pub fn intr_mode_ch(&mut self, n: u8) -> crate::FieldWriter<'_, INTR_RCGN_SPEC, 3, INTR_MODE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, INTR_RCGN_SPEC, 3, INTR_MODE>>::new(self, n * 3)
    }
}
#[doc = "`INTR_RCGN` register"]
pub struct INTR_RCGN_SPEC;
unsafe impl crate::RegisterSpec for INTR_RCGN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

#[doc = "Register `STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "The HUK generation status. 0: HUK is not generated. 1: HUK is generated and valid. 2: HUK is generated but invalid. 3: reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STATUS {
    #[doc = "0: HUK is not generated."]
    NotGenerated     = 0,
    #[doc = "1: HUK is generated and valid."]
    GeneratedValid   = 1,
    #[doc = "2: HUK is generated and invalid."]
    GeneratedInvalid = 2,
}
impl From<STATUS> for u8 {
    #[inline(always)]
    fn from(variant: STATUS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for STATUS {
    type Ux = u8;
}
impl crate::IsEnum for STATUS {}
impl crate::FieldReader<STATUS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<STATUS> {
        match self.bits {
            0 => Some(STATUS::NotGenerated),
            1 => Some(STATUS::GeneratedValid),
            2 => Some(STATUS::GeneratedInvalid),
            _ => None,
        }
    }
    #[doc = "HUK is not generated."]
    #[inline(always)]
    pub fn is_not_generated(&self) -> bool {
        *self == STATUS::NotGenerated
    }
    #[doc = "HUK is generated and valid."]
    #[inline(always)]
    pub fn is_generated_valid(&self) -> bool {
        *self == STATUS::GeneratedValid
    }
    #[doc = "HUK is generated and invalid."]
    #[inline(always)]
    pub fn is_generated_invalid(&self) -> bool {
        *self == STATUS::GeneratedInvalid
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The HUK generation status. 0: HUK is not generated. 1: HUK is generated and valid. 2: HUK is generated but invalid. 3: reserved."]
    #[inline(always)]
    pub fn status(&self) -> crate::FieldReader<STATUS> {
        <crate::FieldReader<STATUS>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:4 - The risk level of HUK. 0-6: the higher the risk level is, the more error bits there are in the PUF SRAM. 7: Error Level, HUK is invalid."]
    #[inline(always)]
    pub fn risk_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - The update request of HUK info. 0: User can update HUK info according to the risk level. 1: The HUK info is expired, and user need to update it."]
    #[inline(always)]
    pub fn update_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

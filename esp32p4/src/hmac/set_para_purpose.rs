#[doc = "Register `SET_PARA_PURPOSE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the HMAC purpose.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PURPOSE {
    #[doc = "5: Downstream mode: both JTAG re-enable and Digital Signature KDF."]
    DownAll              = 5,
    #[doc = "6: Downstream mode: JTAG re-enable."]
    DownJtag             = 6,
    #[doc = "7: Downstream mode: Digital Signature KDF."]
    DownDigitalSignature = 7,
    #[doc = "8: Upstream mode: user HMAC calculation."]
    Up                   = 8,
}
impl From<PURPOSE> for u8 {
    #[inline(always)]
    fn from(variant: PURPOSE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PURPOSE {
    type Ux = u8;
}
impl crate::IsEnum for PURPOSE {}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, PURPOSE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Downstream mode: both JTAG re-enable and Digital Signature KDF."]
    #[inline(always)]
    pub fn down_all(self) -> &'a mut REG::W {
        self.variant(PURPOSE::DownAll)
    }
    #[doc = "Downstream mode: JTAG re-enable."]
    #[inline(always)]
    pub fn down_jtag(self) -> &'a mut REG::W {
        self.variant(PURPOSE::DownJtag)
    }
    #[doc = "Downstream mode: Digital Signature KDF."]
    #[inline(always)]
    pub fn down_digital_signature(self) -> &'a mut REG::W {
        self.variant(PURPOSE::DownDigitalSignature)
    }
    #[doc = "Upstream mode: user HMAC calculation."]
    #[inline(always)]
    pub fn up(self) -> &'a mut REG::W {
        self.variant(PURPOSE::Up)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the HMAC purpose."]
    #[inline(always)]
    pub fn purpose_set(&mut self) -> crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4, PURPOSE> {
        <crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4, PURPOSE>>::new(self, 0)
    }
}
#[doc = "`SET_PARA_PURPOSE` register"]
pub struct SET_PARA_PURPOSE_SPEC;
unsafe impl crate::RegisterSpec for SET_PARA_PURPOSE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}

#[doc = "Register `SET_PARA_PURPOSE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the HMAC purpose, refer to the Table <a href=tab:hmac-key-purpose\">link</a>. \"\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PURPOSE_SET {
    #[doc = "5: Downstream mode for both JTAG re-enable and Digital Signature."]
    DownAll              = 5,
    #[doc = "6: Downstream mode for JTAG re-enable."]
    DownJtag             = 6,
    #[doc = "7: Downstream mode for Digital Signature key derivation."]
    DownDigitalSignature = 7,
    #[doc = "8: Upstream mode for user HMAC calculation."]
    Up                   = 8,
}
impl From<PURPOSE_SET> for u8 {
    #[inline(always)]
    fn from(variant: PURPOSE_SET) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PURPOSE_SET {
    type Ux = u8;
}
impl crate::IsEnum for PURPOSE_SET {}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, PURPOSE_SET>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Downstream mode for both JTAG re-enable and Digital Signature."]
    #[inline(always)]
    pub fn down_all(self) -> &'a mut REG::W {
        self.variant(PURPOSE_SET::DownAll)
    }
    #[doc = "Downstream mode for JTAG re-enable."]
    #[inline(always)]
    pub fn down_jtag(self) -> &'a mut REG::W {
        self.variant(PURPOSE_SET::DownJtag)
    }
    #[doc = "Downstream mode for Digital Signature key derivation."]
    #[inline(always)]
    pub fn down_digital_signature(self) -> &'a mut REG::W {
        self.variant(PURPOSE_SET::DownDigitalSignature)
    }
    #[doc = "Upstream mode for user HMAC calculation."]
    #[inline(always)]
    pub fn up(self) -> &'a mut REG::W {
        self.variant(PURPOSE_SET::Up)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the HMAC purpose, refer to the Table <a href=tab:hmac-key-purpose\">link</a>. \""]
    #[inline(always)]
    pub fn purpose_set(&mut self) -> crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4, PURPOSE_SET> {
        <crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4, PURPOSE_SET>>::new(self, 0)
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

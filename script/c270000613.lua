--Zerg Overlord
--Zerg Overlord
--scripted by Zedja
local SET_ZERG=0xe06
local CARD_HATCHERY=270000606
local TOKEN_LARVA=270000699
local s,id=GetID()
function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)
	--Link Materials: 2 EARTH Insect monsters, including a "Zerg" monster
	Link.AddProcedure(c,s.matfilter,2,2,s.lcheck)
	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e) return e:GetHandler():IsFaceup() and e:GetHandler():GetDestination()~=LOCATION_EXTRA end)
	e1:SetValue(LOCATION_DECKSHF)
	c:RegisterEffect(e1)
	--Your opponent cannot target "Zerg" Spells/Traps you control with card effects
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD)
	e2:SetProperty(EFFECT_FLAG_IGNORE_IMMUNE)
	e2:SetCode(EFFECT_CANNOT_BE_EFFECT_TARGET)
	e2:SetRange(LOCATION_MZONE)
	e2:SetTargetRange(LOCATION_ONFIELD,0)
	e2:SetTarget(function(e,c) return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsSpellTrap() end)
	e2:SetValue(aux.tgoval)
	c:RegisterEffect(e2)
	--Your opponent cannot target "Zerg" monsters this card points to with card effects
	local e3=e2:Clone()
	e3:SetTargetRange(LOCATION_MZONE,LOCATION_MZONE)
	e3:SetTarget(function(e,c) return c:IsFaceup() and c:IsSetCard(SET_ZERG) and e:GetHandler():GetLinkedGroup():IsContains(c) end)
	c:RegisterEffect(e3)
	--If this card is Link Summoned: Activate 1 "Zerg Hatchery" or 1 "Zerg" Continuous Trap from your hand, Deck, or GY
	local e4=Effect.CreateEffect(c)
	e4:SetDescription(aux.Stringid(id,0))
	e4:SetCategory(CATEGORY_LEAVE_GRAVE+CATEGORY_TOFIELD)
	e4:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e4:SetProperty(EFFECT_FLAG_DELAY)
	e4:SetCode(EVENT_SPSUMMON_SUCCESS)
	e4:SetCountLimit(1,id)
	e4:SetCondition(function(e) return e:GetHandler():IsLinkSummoned() end)
	e4:SetTarget(s.acttg)
	e4:SetOperation(s.actop)
	c:RegisterEffect(e4)
	--(Quick Effect): Return 1 "Zerg" Fusion Monster you control to the Extra Deck.
	local e5=Effect.CreateEffect(c)
	e5:SetCategory(CATEGORY_TOEXTRA)
	e5:SetType(EFFECT_TYPE_QUICK_O)
	e5:SetCode(EVENT_FREE_CHAIN)
	e5:SetRange(LOCATION_MZONE)
	e5:SetCountLimit(1,{id,0})
	e5:SetCost(s.fuscost)
	c:RegisterEffect(e5)
	--If a "Larva Token" is Special Summoned to your field: Fusion Summon a "Zerg" Fusion Monster to a zone this card points to
	local e6=Effect.CreateEffect(c)
	e6:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_FUSION_SUMMON)
	e6:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_TRIGGER_O)
	e6:SetCode(EVENT_SPSUMMON_SUCCESS)
	e6:SetRange(LOCATION_MZONE)
	e6:SetCountLimit(1,{id,1})
	e6:SetCondition(s.tkcon)
	e6:SetTarget(s.fustg)
	e6:SetOperation(s.fusop)
	c:RegisterEffect(e6)
end
s.listed_names={id,CARD_HATCHERY}
s.listed_series={SET_ZERG}
s.material_setcode=SET_ZERG
function s.matfilter(c,lc,sumtype,tp)
	return c:IsAttribute(ATTRIBUTE_EARTH,lc,sumtype,tp) and c:IsRace(RACE_INSECT,lc,sumtype,tp)
end
function s.lcheck(g,lc,sumtype,tp)
	return g:IsExists(Card.IsSetCard,1,nil,SET_ZERG,lc,sumtype,tp)
end
function s.fuscostfilter(c)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsFusionMonster() and c:IsAbleToExtraAsCost()
end
function s.fuscost(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.fuscostfilter,tp,LOCATION_MZONE,0,1,nil) end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TODECK)
	local g=Duel.SelectMatchingCard(tp,s.fuscostfilter,tp,LOCATION_MZONE,0,1,1,nil)
	Duel.SendtoExtraP(g,nil,REASON_COST)
end
function s.fusfilter(c,tp)
	return c:IsSetCard(SET_ZERG) and c:IsFusionMonster()
end
function s.tkfilter(c,tp)
	return c:IsCode(TOKEN_LARVA) and c:IsControler(tp)
end
function s.tkcon(e,tp,eg,ep,ev,re,r,rp)
	return eg:IsExists(s.tkfilter,1,nil,tp)
end
function s.fusmat(c,e,tp)
	return c:IsLocation(LOCATION_MZONE) and c:IsControler(tp) and c:IsAbleToGrave()
end
function s.fustg(e,tp,eg,ep,ev,re,r,rp,chk)
	local zone=e:GetHandler():GetLinkedZone(tp)&ZONES_MMZ
	return zone~=0 and Fusion.SummonEffTG({handler=e:GetHandler(),fusfilter=s.fusfilter,matfilter=s.fusmat,zone=zone})(e,tp,eg,ep,ev,re,r,rp,chk)
end
function s.fusop(e,tp,eg,ep,ev,re,r,rp)
	local zone=e:GetHandler():GetLinkedZone(tp)&ZONES_MMZ
	if zone~=0 then Fusion.SummonEffOP({handler=e:GetHandler(),fusfilter=s.fusfilter,matfilter=s.fusmat,zone=zone})(e,tp,eg,ep,ev,re,r,rp) end
end
function s.actfilter(c,tp)
	if c:IsForbidden() then return false end
	if c:IsCode(CARD_HATCHERY) then return true end
	return Duel.GetLocationCount(tp,LOCATION_SZONE)>0 and c:IsSetCard(SET_ZERG) and c:IsContinuousTrap() and c:CheckUniqueOnField(tp)
end
function s.acttg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.actfilter,tp,LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE,0,1,nil,tp) end
	Duel.SetOperationInfo(0,CATEGORY_TOFIELD,nil,1,tp,LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE)
end
function s.actop(e,tp,eg,ep,ev,re,r,rp)
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TOFIELD)
	local sc=Duel.SelectMatchingCard(tp,s.actfilter,tp,LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE,0,1,1,nil,tp):GetFirst()
	if not sc then return end
	if sc:IsFieldSpell() then
		local fc=Duel.GetFieldCard(tp,LOCATION_FZONE,0)
		if fc then
			Duel.SendtoGrave(fc,REASON_RULE)
			Duel.BreakEffect()
		end
		Duel.MoveToField(sc,tp,tp,LOCATION_FZONE,POS_FACEUP,true)
	else
		Duel.MoveToField(sc,tp,tp,LOCATION_SZONE,POS_FACEUP,true)
	end
end

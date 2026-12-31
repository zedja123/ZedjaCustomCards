--Zerg Mutalisk
--Zerg Mutalisk
--scripted by Zedja
local SET_ZERG=0xe06
local COUNTER_EVOLUTION=0xe06
local TOKEN_LARVA=270000699
local CARD_SPIRE=270000609
local s,id=GetID()
function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)
	--Fusion Materials: 2 "Larva Tokens"
	Fusion.AddProcCodeRep(c,TOKEN_LARVA,2,false,false)
	--Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Spire"
	Fusion.AddContactProc(c,s.contactfil,s.contactop,s.splimit,s.contactcon)
	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e) return e:GetHandler():IsFaceup() and e:GetHandler():GetDestination()~=LOCATION_EXTRA end)
	e1:SetValue(LOCATION_DECKSHF)
	c:RegisterEffect(e1)
	--Return this card to the Extra Deck
	local e2=Effect.CreateEffect(c)
	e2:SetDescription(aux.Stringid(id,1))
	e2:SetCategory(CATEGORY_TOEXTRA)
	e2:SetType(EFFECT_TYPE_QUICK_O)
	e2:SetCode(EVENT_FREE_CHAIN)
	e2:SetRange(LOCATION_MZONE)
	e2:SetCountLimit(1,id)
	e2:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER_E)
	e2:SetCost(s.burrowcost)
	e2:SetTarget(s.burrowtg)
	e2:SetOperation(s.burrowop)
	c:RegisterEffect(e2)
	--Return 1 card your opponent controls to the hand
	local e3=Effect.CreateEffect(c)
	e3:SetDescription(aux.Stringid(id,0))
	e3:SetCategory(CATEGORY_TOHAND)
	e3:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e3:SetProperty(EFFECT_FLAG_DELAY+EFFECT_FLAG_CARD_TARGET)
	e3:SetCode(EVENT_SPSUMMON_SUCCESS)
	e3:SetTarget(s.target)
	e3:SetOperation(s.operation)
	c:RegisterEffect(e3)
end
s.listed_names={id,TOKEN_LARVA,CARD_SPIRE}
s.listed_series={SET_ZERG}
function s.contactfil(tp)
	return Duel.GetReleaseGroup(tp)
end
function s.contactop(g)
	Duel.Release(g,REASON_COST|REASON_MATERIAL)
end
function s.splimit(e,se,sp,st)
	if not se then return false end
	local hc=se:GetHandler()
	--Allow this card's own Contact Fusion procedure, or a Fusion Summon by a Zerg card effect.
	return (se:GetCode()==EFFECT_SPSUMMON_PROC and hc==e:GetHandler())
		or ((st&SUMMON_TYPE_FUSION)==SUMMON_TYPE_FUSION and hc and hc:IsSetCard(SET_ZERG))
end
function s.contactcon(tp)
	return Duel.IsExistingMatchingCard(aux.FaceupFilter(Card.IsCode,CARD_SPIRE),tp,LOCATION_ONFIELD,0,1,nil)
end
function s.burrowfilter(c,tp)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsCanRemoveCounter(tp,COUNTER_EVOLUTION,2,REASON_COST)
end
function s.burrowcost(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.burrowfilter,tp,LOCATION_ONFIELD,0,1,nil,tp) end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_FACEUP)
	local g=Duel.SelectMatchingCard(tp,s.burrowfilter,tp,LOCATION_ONFIELD,0,1,1,nil,tp)
	Duel.HintSelection(g)
	g:GetFirst():RemoveCounter(tp,COUNTER_EVOLUTION,2,REASON_COST)
end
function s.burrowtg(e,tp,eg,ep,ev,re,r,rp,chk)
	local c=e:GetHandler()
	if chk==0 then return c:IsAbleToExtra() end
	Duel.SetOperationInfo(0,CATEGORY_TOEXTRA,c,1,tp,0)
end
function s.burrowop(e,tp,eg,ep,ev,re,r,rp)
	local c=e:GetHandler()
	if c:IsRelateToEffect(e) then
		Duel.SendtoDeck(c,nil,SEQ_DECKSHUFFLE,REASON_EFFECT)
	end
end
--Highest number of Evolution Counters on a "Zerg Spire" you control
function s.evolution(tp)
	local g=Duel.GetMatchingGroup(aux.FaceupFilter(Card.IsCode,CARD_SPIRE),tp,LOCATION_ONFIELD,0,nil):Filter(aux.NOT(Card.IsDisabled),nil)
	return #g>0 and g:GetMaxGroup(Card.GetCounter,COUNTER_EVOLUTION):GetFirst():GetCounter(COUNTER_EVOLUTION) or 0
end
function s.filter(c,evo)
	return evo>=5 and c:IsAbleToDeck() or evo<5 and c:IsAbleToHand()
end
function s.target(e,tp,eg,ep,ev,re,r,rp,chk,chkc)
	local evo=s.evolution(tp)
	if chkc then return chkc:IsControler(1-tp) and chkc:IsLocation(LOCATION_ONFIELD) and s.filter(chkc,evo) end
	if chk==0 then return Duel.IsExistingTarget(s.filter,tp,0,LOCATION_ONFIELD,1,nil,evo) end
	Duel.Hint(HINT_SELECTMSG,tp,evo>=5 and HINTMSG_TODECK or HINTMSG_RTOHAND)
	local g=Duel.SelectTarget(tp,s.filter,tp,0,LOCATION_ONFIELD,1,evo>=3 and 2 or 1,nil,evo)
	local cat=evo>=5 and CATEGORY_TODECK or CATEGORY_TOHAND
	e:SetCategory(cat)
	Duel.SetOperationInfo(0,cat,g,#g,1-tp,0)
end
function s.operation(e,tp,eg,ep,ev,re,r,rp)
	local g=Duel.GetTargetCards(e)
	if #g==0 then return end
	if s.evolution(tp)>=5 then
		Duel.SendtoDeck(g,nil,SEQ_DECKSHUFFLE,REASON_EFFECT)
	else
		Duel.SendtoHand(g,nil,REASON_EFFECT)
	end
end
